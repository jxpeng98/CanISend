# Sourced only by smoke_agent_v4_mcp.sh inside its isolated dual-Pack fixture.
revision_assert() {
  local check="$1"
  shift
  if ! jq -e "$@" >/dev/null; then
    echo "Agent v4 MCP smoke: revision check failed ($check)" >&2
    exit 1
  fi
}

# Every step uses the last observed Application revision and a new Broker binding.
revision_step() {
  local operation="$1" fields="$2" arguments commit
  arguments="$(jq -c --argjson fields "$fields" '
    {application_id: .application.id, expected_revision: .application.revision} + $fields
  ' <<< "$revision_snapshot")"
  mcp_tool_call "canisend_${operation//./_}_preview" "$arguments"
  assert_mcp_operation "$operation.preview"
  capture_preview_binding
  commit="$(jq -c --arg token "$MCP_PREVIEW_TOKEN" --arg digest "$MCP_PREVIEW_SHA256" '
    {application_id, preview_token: $token, preview_sha256: $digest, request_confirmation: true}
    + (if .request_private_read then {request_private_read} else {} end)
  ' <<< "$arguments")"
  mcp_tool_call "canisend_${operation//./_}_commit" "$commit"
  assert_mcp_operation "$operation.commit"
  if [[ "$mcp_confirmed" != true ]] || ! jq -e --argjson args "$arguments" '
    .result.structuredContent.data.snapshot.application |
    .id == $args.application_id and .revision == ($args.expected_revision + 1)
  ' <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: $operation missing confirmation or wrong revision" >&2
    exit 1
  fi
  revision_snapshot="$(jq -c '.result.structuredContent.data.snapshot' <<< "$MCP_RESPONSE")"
}

# Supply valid permissions, revision and destination so only readiness blocks the preview.
reject_premature_delivery() {
  local remaining="$1" args destination
  args="$(jq -c '{application_id: .application.id, expected_revision: .application.revision}' <<< "$revision_snapshot")"
  destination="applications/$(jq -r '.application_id' <<< "$args")/exports/premature"
  revision_assert "remaining stale documents" --argjson count "$remaining" '
    [.deliverables[] | select(.state == "stale")] | length == $count
  ' <<< "$revision_snapshot"
  if (( remaining > 0 )); then
    mcp_tool_call canisend_review_disposition_preview "$(jq -c '. + {request_private_read:true}' <<< "$args")"
    revision_assert "premature approval" '.error.data.code == "workspace.conflict"' <<< "$MCP_RESPONSE"
  fi
  mcp_tool_call canisend_export_prepare_preview "$(jq -c --arg destination "$destination" '
    . + {destination:$destination, request_private_export:true}' <<< "$args")"
  revision_assert "premature export" '.error.data.code == "workspace.conflict"' <<< "$MCP_RESPONSE"
  [[ ! -e "$workspace/$destination" ]]
  mcp_tool_call canisend_application_show "$(jq -c '{application_id}' <<< "$args")"
  assert_mcp_operation application.show
  revision_assert "refusal preserved state" --argjson current "$revision_snapshot" '
    .result.structuredContent.data.snapshot == $current
  ' <<< "$MCP_RESPONSE"
}

revise_pasted_source() {
  local original="$1" revision_snapshot replacement
  revision_snapshot="$(jq -c '.result.structuredContent.data.snapshot' "$original")"
  # Change the main instruction and shift the nested span by a multibyte prefix.
  replacement="$(jq -c '
    "更新 — Label the example Programme management. " as $prefix |
    {source: .requirements[0].source_span.content,
     text: ($prefix + (.requirements | max_by(.source_span.end_byte).statement)),
     requirements: (.requirements | map({key:.id, value:{
       category, priority,
       statement: (if .source_span.start_byte == 0 then $prefix + .statement else .statement end),
       start_byte: (if .source_span.start_byte == 0 then 0 else .source_span.start_byte + ($prefix | utf8bytelength) end),
       end_byte: (.source_span.end_byte + ($prefix | utf8bytelength))
     }}) | from_entries)}
  ' <<< "$revision_snapshot")"
  revision_step source.revise "$replacement"
}

# A returning user should see one relevant read without consenting to private content.
check_resume_hint() {
  local id="$1" action="$2"
  "$binary" --workspace "$workspace" app show -a "$id" --json |
    revision_assert "resume via $action" --arg action "$action" --argjson snapshot "$revision_snapshot" '
      .ok and .data.snapshot == $snapshot and [.next_actions[].action] == [$action]
      and (.required_consents | length) == 0
    '
}

# Check the same files a returning applicant sees. Keep private test output out of logs.
check_revision_text() {
  local label="$1" id="$2" review listing previous current bodies body
  local prefix="applications/$id/exports"
  if review="$("$binary" -w "$workspace" review show -a "$id" --text 2>&1)" ||
    [[ "$review" != *consent.required* || "$review" == *PRIVATE-MCP* ]]; then
    echo "Agent v4 MCP smoke: $label review did not protect private text" >&2
    exit 1
  fi
  review="$("$binary" -w "$workspace" review show -a "$id" --confirm-private-read --text)"
  bodies="$("$binary" -w "$workspace" review show -a "$id" --confirm-private-read --json |
    jq -er '.data.deliverables[] | .content | fromjson | .sections[].body.text')"
  while IFS= read -r body; do
    # Native Windows jq terminates each output line with CRLF. read strips only LF.
    body="${body%$'\r'}"
    if [[ "$review" != *"$body"* ]]; then
      echo "Agent v4 MCP smoke: $label review omitted draft text" >&2
      exit 1
    fi
  done <<< "$bodies"
  if [[ "$review" != *"Programme management"* || "$review" != *"Evidence citations"* ||
        "$review" == *canisend.deliverable-document* || "$review" == *sha256* ]]; then
    echo "Agent v4 MCP smoke: $label text review is missing prose or contains raw records" >&2
    exit 1
  fi
  listing="$("$binary" -w "$workspace" export list -a "$id" --text)"
  previous="$("$binary" -w "$workspace" export show -a "$id" --destination "$prefix/$label-smoke" --text)"
  current="$("$binary" -w "$workspace" export show -a "$id" --destination "$prefix/$label-revised-smoke" --text)"
  if [[ "$listing" != *"Current snapshot"*"$prefix/$label-revised-smoke"*"Other snapshots"*"$prefix/$label-smoke"* ||
        "$previous" != *"different snapshot"* || "$current" != *"match the current application snapshot"* ]]; then
    echo "Agent v4 MCP smoke: $label current and previous exports are ambiguous" >&2
    exit 1
  fi
}

resume_revision() {
  local label="$1" plan="$2" drafts="$3" original id show revision_snapshot draft final edits remaining
  original="$smoke_root/$label-lifecycle-final.json"
  id="$(jq -er '.result.structuredContent.data.snapshot.application.id' "$original")"
  show="$(jq -nc --arg id "$id" '{application_id:$id}')"
  mcp_tool_call canisend_application_show "$show"
  assert_mcp_operation application.show
  revision_snapshot="$(jq -c '.result.structuredContent.data.snapshot' <<< "$MCP_RESPONSE")"
  revision_assert "$label restart and invalidation" --slurpfile before "$original" '
    $before[0].result.structuredContent.data.snapshot as $old |
    .pack == $old.pack and .application.id == $old.application.id and .application.revision == ($old.application.revision + 1)
    and .plan.id == $old.plan.id and .plan.state == "stale"
    and (.requirements | map(.id) | sort) == ($old.requirements | map(.id) | sort)
    and all(.requirements[]; .confirmation == "proposed" and .confirmed_by == null and .confirmed_at == null
      and .source_span.content.id == $old.requirements[0].source_span.content.id
      and .source_span.content.revision == 2
      and .source_span.content.sha256 != $old.requirements[0].source_span.content.sha256)
    and any(.requirements[]; .statement | contains("Programme management"))
    and (.deliverables | map({id,content,evidence_inputs}) | sort_by(.id)) ==
        ($old.deliverables | map({id,content,evidence_inputs}) | sort_by(.id))
  ' <<< "$revision_snapshot"
  check_resume_hint "$id" requirement.list
  remaining="$(jq -r 'length' <<< "$drafts")"
  reject_premature_delivery "$remaining"
  revision_step requirement.confirm "$(jq -c '
    {decisions: [.requirements[] | {requirement_id:.id, decision:"confirm"}]}
  ' <<< "$revision_snapshot")"
  check_resume_hint "$id" plan.show
  local displayed_plan
  displayed_plan="$("$binary" -w "$workspace" plan show -a "$id" --text)"
  if [[ "$displayed_plan" != *"Plan: Stale"* || "$displayed_plan" == *"Plan: current"* ]]; then
    echo "Agent v4 MCP smoke: $label superseded plan still appears current" >&2
    exit 1
  fi
  revision_step plan.propose "$(jq -nc --argjson plan "$plan" '{decision:"proceed", deliverables:$plan}')"
  revision_step plan.confirm '{}'
  check_resume_hint "$id" deliverable.list
  # The academic letter renders paragraph bodies without section headings.
  edits="$(jq -ec --argjson current "$revision_snapshot" '
    .[] | .kind as $kind |
    .deliverable_id = ($current.deliverables[] | select(.kind == ($current.pack.id + ":" + $kind)).id) |
    del(.kind) | .content |= (fromjson | .sections[0].body.text |= ("Programme management — " + .) | tojson)
  ' <<< "$drafts")"
  while IFS= read -r draft; do
    revision_step deliverable.revise "$draft"
    check_resume_hint "$id" deliverable.list
    remaining=$((remaining - 1))
    reject_premature_delivery "$remaining"
  done <<< "$edits"
  mcp_tool_call canisend_review_inspect "$(jq -c '. + {request_private_read:true}' <<< "$show")"
  assert_mcp_operation review.inspect
  [[ "$mcp_confirmed" == true ]]
  revision_assert "$label reviewed content" --argjson current "$revision_snapshot" '
    .result.structuredContent.data |
    .stored.snapshot == $current and (.deliverables | length) == ($current.deliverables | length)
    and all(.deliverables[]; (.content | fromjson | .sections[0].body.text | startswith("Programme management")))
  ' <<< "$MCP_RESPONSE"
  revision_step review.disposition '{"request_private_read":true}'
  mcp_tool_call canisend_application_show "$show"
  assert_mcp_operation application.show
  final="$smoke_root/revisions/$label-approved.json"
  printf '%s\n' "$MCP_RESPONSE" > "$final"
  revision_assert "$label approved snapshot" --slurpfile before "$original" --argjson approved "$revision_snapshot" '
    $before[0].result.structuredContent.data.snapshot as $old |
    .result.structuredContent.data.snapshot |
    . == $approved and .pack == $old.pack and .plan.id == $old.plan.id and .plan.state == "confirmed"
    and .application.revision == ($old.application.revision + 5 + ($old.deliverables | length))
    and all(.requirements[]; .confirmation == "confirmed")
    and all(.deliverables[]; . as $new | .state == "approved" and any($old.deliverables[];
      .id == $new.id and .kind == $new.kind and .evidence_inputs == $new.evidence_inputs
      and .content.sha256 != $new.content.sha256))
  ' "$final"
  check_resume_hint "$id" export.list
  qualify_export "$label-revised" "$id" "$smoke_root/revisions" "$final" 2
  check_revision_text "$label" "$id"
  revision_assert "$label new PDF bindings" --argjson approved "$revision_snapshot" --slurpfile prior "$smoke_root/$label-export-final.json" '
    .result.structuredContent.data.manifest.documents as $docs |
    all($approved.deliverables[]; . as $item | any($docs[];
      .deliverable_id == $item.id and .deliverable_revision == $item.revision
      and .source_sha256 == $item.content.sha256
      and (.pdf_sha256 as $pdf | all($prior[0].result.structuredContent.data.manifest.documents[]; .pdf_sha256 != $pdf))))
  ' "$smoke_root/revisions/$label-revised-export-final.json"
  "$binary" --workspace "$workspace" export show --application "$id" \
    --destination "applications/$id/exports/$label-smoke" --json |
    jq -e --slurpfile prior "$smoke_root/$label-export-final.json" '
      .ok and .data.manifest == $prior[0].result.structuredContent.data.manifest
    ' >/dev/null
}

qualify_revisions() {
  local label approved id recovered="$smoke_root/revisions/restored"
  mkdir -p "$smoke_root/revisions/resume"
  start_mcp_session "$binary" "$workspace" "$smoke_root/revisions"
  for label in generic academic; do
    revise_pasted_source "$smoke_root/$label-lifecycle-final.json"
  done
  finish_mcp_session
  start_mcp_session "$binary" "$workspace" "$smoke_root/revisions/resume"
  resume_revision generic "$generic_plan" "$generic_drafts"
  resume_revision academic "$academic_plan" "$academic_drafts"
  finish_mcp_session
  "$binary" --workspace "$workspace" workspace check --json | jq -e '.ok and .data.ok' >/dev/null
  # Restore again after the edits. Only canonical state belongs in the backup.
  "$binary" --workspace "$workspace" workspace backup "$smoke_root/revisions/backup" --json |
    jq -e '.ok' >/dev/null
  "$binary" workspace restore "$smoke_root/revisions/backup" "$recovered" --json |
    jq -e '.ok and .data.application_count == 2' >/dev/null
  local candidate
  candidate="$("$binary" -w "$recovered" local-task candidate-show --task "$local_task_id" --confirm-private-read --text)"
  if [[ "$candidate" != *"PRIVATE-MCP-GENERIC-DELIVERABLE"* || "$candidate" != *"Evidence citations"* ||
        "$candidate" == *canisend.deliverable-document* ]]; then
    echo "Agent v4 MCP smoke: restored local draft is unreadable" >&2
    exit 1
  fi
  for label in generic academic; do
    approved="$smoke_root/revisions/$label-approved.json"
    id="$(jq -er '.result.structuredContent.data.snapshot.application.id' "$approved")"
    "$binary" --workspace "$recovered" application show --application "$id" --json |
      jq -e --slurpfile expected "$approved" '.ok and .data == $expected[0].result.structuredContent.data' >/dev/null
    "$binary" -w "$recovered" export list -a "$id" --text | grep -F "No export matches this snapshot" >/dev/null
    "$binary" --workspace "$recovered" export list --application "$id" --json |
      jq -e '.ok and .data.exports == []' >/dev/null
  done
  "$binary" --workspace "$recovered" workspace check --json | jq -e '.ok and .data.ok' >/dev/null
  echo "Agent v4 MCP smoke: dual-Pack Source correction, restart, review and fresh export passed"
}
