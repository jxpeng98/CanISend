#!/usr/bin/env bash
set -euo pipefail

# Usage: smoke_agent_v4_mcp.sh OLD_CLI NEW_FIXTURE_DIRECTORY [UPGRADED_CLI]
# Current build: revise and re-export both Applications after checking the initial backup.
# With an upgrade pair, exercise the restored copy instead (the old CLI may predate revision).
binary="${1:-target/release/canisend}"
smoke_root="${2:-${TMPDIR:-/tmp}/canisend-agent-v4-mcp-smoke}"
script_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
source "$script_dir/lib/native_paths.sh"
binary="$(canisend_absolute_path "$binary")"
smoke_root="$(canisend_absolute_path "$smoke_root")"
upgrade_binary=""
if [[ $# -ge 3 ]]; then
  upgrade_binary="$(canisend_absolute_path "$3")"
  if [[ ! -x "$upgrade_binary" || ! -f "$upgrade_binary" ]]; then
    echo "Agent v4 MCP smoke: upgrade binary is not executable: $upgrade_binary" >&2
    exit 1
  fi
fi
registered_binary="$binary"
if command -v cygpath >/dev/null 2>&1; then
  registered_binary="$(cygpath -w "$binary")"
fi

if [[ ! -x "$binary" ]]; then
  echo "Agent v4 MCP smoke: binary is not executable: $binary" >&2
  exit 1
fi
if [[ -e "$smoke_root" || -L "$smoke_root" ]]; then
  echo "Agent v4 MCP smoke: destination must not exist: $smoke_root" >&2
  exit 1
fi
for command in jq; do
  if ! command -v "$command" >/dev/null 2>&1; then
    echo "Agent v4 MCP smoke: required command is missing: $command" >&2
    exit 1
  fi
done
if ! command -v cygpath >/dev/null 2>&1 \
  && ! command -v mkfifo >/dev/null 2>&1; then
  echo "Agent v4 MCP smoke: required command is missing: mkfifo" >&2
  exit 1
fi

mcp_pid=""
mcp_fds_open=false
cleanup_mcp_session() {
  if [[ "$mcp_fds_open" == true ]]; then
    exec 3>&-
    exec 4<&-
    mcp_fds_open=false
  fi
  if [[ -n "$mcp_pid" ]] && kill -0 "$mcp_pid" 2>/dev/null; then
    kill "$mcp_pid" 2>/dev/null || true
    wait "$mcp_pid" 2>/dev/null || true
  fi
  mcp_pid=""
}
trap cleanup_mcp_session EXIT

MCP_RESPONSE=""
MCP_NEXT_ID=100
mcp_request() {
  local request="$1"
  mcp_confirmed=false
  printf '%s\n' "$request" >&3
  while IFS= read -r MCP_RESPONSE <&4; do
    if jq -e '.method == "elicitation/create"' <<< "$MCP_RESPONSE" >/dev/null; then
      mcp_confirmed=true
      # Synthetic fixture peer only: this does not qualify a real Host or human confirmation.
      jq -c '{jsonrpc: "2.0", id: .id, result: {
        action: "accept", content: {confirm: true}
      }}' <<< "$MCP_RESPONSE" >&3
      continue
    fi
    return
  done
  echo "Agent v4 MCP smoke: server closed before a dynamic response" >&2
  if [[ -f "$mcp_stderr" ]]; then
    sed -n '1,120p' "$mcp_stderr" >&2
  fi
  exit 1
}

mcp_tool_call() {
  local tool="$1"
  local arguments="$2"
  MCP_NEXT_ID=$((MCP_NEXT_ID + 1))
  mcp_request "$(
    jq -nc \
      --argjson id "$MCP_NEXT_ID" \
      --arg tool "$tool" \
      --argjson arguments "$arguments" \
      '{jsonrpc: "2.0", id: $id, method: "tools/call", params: {
        name: $tool,
        arguments: $arguments
      }}'
  )"
}

assert_mcp_operation() {
  local operation="$1"
  if ! jq -e --arg operation "$operation" '
    .result.isError == false
    and (
      .result.structuredContent.operation //
      .result.structuredContent.preview.operation
    ) == $operation
  ' <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: expected successful operation $operation" >&2
    jq -c . <<< "$MCP_RESPONSE" >&2 || true
    exit 1
  fi
}

assert_mcp_failure() {
  if ! jq -e '
    (.error | type == "object") or (.result.isError == true)
  ' <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: expected a fail-closed MCP response" >&2
    jq -c . <<< "$MCP_RESPONSE" >&2 || true
    exit 1
  fi
}

capture_preview_binding() {
  MCP_PREVIEW_TOKEN="$(
    jq -er '.result.structuredContent.preview_token' <<< "$MCP_RESPONSE"
  )"
  MCP_PREVIEW_SHA256="$(
    jq -er '.result.structuredContent.preview.data.preview_sha256' <<< "$MCP_RESPONSE"
  )"
}

mkdir -p "$smoke_root/candidates"
workspace="$smoke_root/workspace"
backup="$smoke_root/workspace-backup"
restored="$smoke_root/workspace-restored"
generic_candidate="$smoke_root/candidates/generic.json"
academic_candidate="$smoke_root/candidates/academic.json"
profile_source="$smoke_root/candidates/profile.md"

generic_source_text="MCP-V4-GENERIC-PRIVATE-SENTINEL requires a project narrative."
jq -n \
  --arg source_text "$generic_source_text" \
  '{
  title: "Packaged generic MCP fixture",
  opportunity_metadata: {
    organization: {type: "short-text", value: "Example Foundation"},
    reference: {type: "short-text", value: "MCP-V4-001"}
  },
  application_metadata: {
    status: {type: "choice", value: "planning"}
  },
  source_text: $source_text,
  requirements: [{
    category: "format",
    statement: $source_text,
    priority: "mandatory",
    start_byte: 0,
    end_byte: ($source_text | utf8bytelength)
  }]
}' > "$generic_candidate"

academic_source_text="MCP-V4-ACADEMIC-PRIVATE-SENTINEL requires an academic CV."
jq -n \
  --arg source_text "$academic_source_text" \
  '{
  title: "Packaged academic MCP fixture",
  opportunity_metadata: {
    institution: {type: "short-text", value: "Example University"}
  },
  application_metadata: {},
  source_text: $source_text,
  requirements: [{
    category: "qualification",
    statement: $source_text,
    priority: "mandatory",
    start_byte: 0,
    end_byte: ($source_text | utf8bytelength)
  }]
}' > "$academic_candidate"

printf '%s\n' \
  '# Profile' \
  '' \
  'MCP Fixture Candidate' \
  'mcp-fixture@candidate.invalid' \
  'MCP-V4-PROFILE-PRIVATE-SENTINEL managed a cross-domain programme.' \
  > "$profile_source"

"$binary" --workspace "$workspace" workspace init --json \
  > "$smoke_root/workspace-init.json"
"$binary" --workspace "$workspace" host setup \
  --host codex \
  --executable "$registered_binary" \
  --json > "$smoke_root/codex-setup.json"
"$binary" --workspace "$workspace" host setup \
  --host codex \
  --executable "$registered_binary" \
  --json > "$smoke_root/codex-setup-repeat.json"
"$binary" --workspace "$workspace" host status \
  --host codex \
  --executable "$registered_binary" \
  --json > "$smoke_root/codex-status.json"
"$binary" resource list --json > "$smoke_root/resources.json"

jq -e \
  --slurpfile resources "$smoke_root/resources.json" \
  --slurpfile setup "$smoke_root/codex-setup.json" \
  --slurpfile repeat "$smoke_root/codex-setup-repeat.json" \
  --slurpfile status "$smoke_root/codex-status.json" '
    . as $manifest |
    ($resources[0].data.resources | INDEX(.id)) as $catalog |
    ($setup[0]) as $setup |
    ($repeat[0]) as $repeat |
    ($status[0]) as $status |
    $setup.ok == true
    and $setup.operation == "host.setup"
    and $setup.status == "ready"
    and $setup.data.host == "codex"
    and $setup.data.scope == "project"
    and $setup.data.skills.state == "installed"
    and $setup.data.mcp.protocol_version == "2025-11-25"
    and $setup.data.mcp.configuration_target == ".codex/config.toml"
    and ($setup.data.mcp.registration_command | contains("mcp serve"))
    and ($setup.data.mcp.tools | length) == 44
    and ($setup.data.mcp.read_only_tools | length) == 31
    and ($setup.data.mcp.guarded_write_tools | length) == 13
    and $setup.data.mcp_configuration_mutated == false
    and $repeat.ok == true
    and $repeat.data.skills.state == "up-to-date"
    and $repeat.data.skills.files == $setup.data.skills.files
    and $status.ok == true
    and $status.operation == "host.status"
    and $status.status == "ready"
    and $status.data.scope == "project"
    and $status.data.skills.state == "up-to-date"
    and $status.data.mcp_configuration_mutated == false
    and ($status.data.skills.skills | map(del(.resource_version)) | sort_by(.id)) == [
      {"file_count": 2, "id": "canisend-application-workflow", "installed_file_count": 2, "state": "up-to-date"},
      {"file_count": 2, "id": "canisend-intake", "installed_file_count": 2, "state": "up-to-date"},
      {"file_count": 3, "id": "canisend-materials", "installed_file_count": 3, "state": "up-to-date"},
      {"file_count": 2, "id": "canisend-review-export", "installed_file_count": 2, "state": "up-to-date"},
      {"file_count": 2, "id": "canisend-workspace", "installed_file_count": 2, "state": "up-to-date"}
    ]
    and ($status.data.skills.skills | all(.[];
      .resource_version == $catalog["skill." + .id].version
    ))
    and $manifest.format == "canisend.agent-host-resources/v4"
    and $manifest.protocol == "canisend.agent/v4"
    and $manifest.workspace_format == "canisend.workspace/v4"
    and $manifest.resource_format == "canisend.agent-host-resources/v4"
    and $manifest.host == "codex"
    and ($manifest.task_resource_model_sha256 | test("^[0-9a-f]{64}$"))
    and $manifest.files == $setup.data.skills.files
    and ($manifest.files | length) == 11
    and ($manifest.files | all(.[];
      .resource_version == $catalog[.resource_id].version
      and .size == $catalog[.resource_id].size
      and .sha256 == $catalog[.resource_id].sha256
      and .size > 0
      and (.sha256 | test("^[0-9a-f]{64}$"))
    ))
    and ($manifest.files | map(.resource_id) | sort) == [
      "skill.canisend-application-workflow",
      "skill.canisend-application-workflow.openai",
      "skill.canisend-intake",
      "skill.canisend-intake.openai",
      "skill.canisend-materials",
      "skill.canisend-materials.openai",
      "skill.canisend-materials.typst",
      "skill.canisend-review-export",
      "skill.canisend-review-export.openai",
      "skill.canisend-workspace",
      "skill.canisend-workspace.openai"
    ]
  ' "$workspace/.agents/canisend-agent-v4.json" >/dev/null
test ! -e "$workspace/.codex/config.toml"
test ! -e "$workspace/.mcp.json"
"$binary" --workspace "$workspace" application create \
  --pack org.canisend.generic-application \
  --candidate "$generic_candidate" \
  --json > "$smoke_root/generic-create.json"
"$binary" --workspace "$workspace" application create \
  --pack org.canisend.academic-job \
  --candidate "$academic_candidate" \
  --json > "$smoke_root/academic-create.json"
"$binary" --workspace "$workspace" profile-source import \
  "$profile_source" \
  --sensitivity private-local \
  --confirm-private-read \
  --json > "$smoke_root/profile-source-import.json"
"$binary" --workspace "$workspace" profile-source list --json \
  > "$smoke_root/profile-source-list.json"

generic_id="$(jq -er '.data.stored.snapshot.application.id' "$smoke_root/generic-create.json")"
academic_id="$(jq -er '.data.stored.snapshot.application.id' "$smoke_root/academic-create.json")"
generic_requirement_id="$(jq -er '.data.stored.snapshot.requirements[0].id' "$smoke_root/generic-create.json")"
academic_requirement_id="$(jq -er '.data.stored.snapshot.requirements[0].id' "$smoke_root/academic-create.json")"
generic_source="$(jq -ec '.data.stored.snapshot.requirements[0].source_span.content' "$smoke_root/generic-create.json")"
academic_source="$(jq -ec '.data.stored.snapshot.requirements[0].source_span.content' "$smoke_root/academic-create.json")"
profile_source_id="$(jq -er '.data.source.id' "$smoke_root/profile-source-import.json")"
profile_source_revision="$(jq -er '.data.source.revision' "$smoke_root/profile-source-import.json")"
profile_source_sha256="$(jq -er '.data.source.original.sha256' "$smoke_root/profile-source-import.json")"
"$binary" --workspace "$workspace" profile association list \
  --application "$generic_id" --json > "$smoke_root/profile-association-list.json"
"$binary" --workspace "$workspace" evidence association list \
  --application "$generic_id" --json > "$smoke_root/evidence-association-list.json"

write_initialize() {
  jq -nc --arg application_id "$generic_id" '{
    jsonrpc: "2.0",
    id: 1,
    method: "initialize",
    params: {
      protocolVersion: "2025-11-25",
      capabilities: {},
      clientInfo: {name: "canisend-packaged-smoke", version: "1.0"}
    }
  }'
  jq -nc '{jsonrpc: "2.0", method: "notifications/initialized"}'
}

{
  write_initialize
  jq -nc '{jsonrpc: "2.0", id: 2, method: "tools/list", params: {}}'
  jq -nc '{
    jsonrpc: "2.0",
    id: 3,
    method: "tools/call",
    params: {name: "canisend_workspace_status", arguments: {}}
  }'
  jq -nc '{
    jsonrpc: "2.0",
    id: 4,
    method: "tools/call",
    params: {name: "canisend_workspace_check", arguments: {}}
  }'
  jq -nc '{
    jsonrpc: "2.0",
    id: 5,
    method: "tools/call",
    params: {name: "canisend_application_list", arguments: {}}
  }'
  jq -nc --arg application_id "$generic_id" '{
    jsonrpc: "2.0",
    id: 6,
    method: "tools/call",
    params: {
      name: "canisend_application_show",
      arguments: {application_id: $application_id}
    }
  }'
  jq -nc --arg application_id "$academic_id" '{
    jsonrpc: "2.0",
    id: 7,
    method: "tools/call",
    params: {
      name: "canisend_application_show",
      arguments: {application_id: $application_id}
    }
  }'
  jq -nc '{
    jsonrpc: "2.0",
    id: 8,
    method: "tools/call",
    params: {name: "canisend_profile_source_list", arguments: {}}
  }'
  jq -nc --arg application_id "$generic_id" '{
    jsonrpc: "2.0",
    id: 9,
    method: "tools/call",
    params: {
      name: "canisend_profile_association_list",
      arguments: {application_id: $application_id}
    }
  }'
  jq -nc --arg application_id "$generic_id" '{
    jsonrpc: "2.0",
    id: 10,
    method: "tools/call",
    params: {
      name: "canisend_evidence_association_list",
      arguments: {application_id: $application_id}
    }
  }'
  jq -nc \
    --arg application_id "$generic_id" \
    --arg profile_source_id "$profile_source_id" \
    --argjson profile_source_revision "$profile_source_revision" \
    --arg profile_source_sha256 "$profile_source_sha256" '{
    jsonrpc: "2.0",
    id: 11,
    method: "tools/call",
    params: {
      name: "canisend_profile_association_preview",
      arguments: {
        application_id: $application_id,
        profile_source: {
          id: $profile_source_id,
          revision: $profile_source_revision,
          sha256: $profile_source_sha256
        },
        change: "associate"
      }
    }
  }'
  jq -nc '{
    jsonrpc: "2.0",
    id: 12,
    method: "tools/call",
    params: {name: "canisend_agent_v3_context", arguments: {}}
  }'
  for pack_context in \
    "$generic_id:$generic_requirement_id:13" \
    "$academic_id:$academic_requirement_id:17"; do
    application_id="${pack_context%%:*}"
    remainder="${pack_context#*:}"
    requirement_id="${remainder%%:*}"
    base_id="${remainder##*:}"
    jq -nc --arg application_id "$application_id" --argjson id "$base_id" '{
      jsonrpc: "2.0", id: $id, method: "tools/call",
      params: {name: "canisend_requirement_list", arguments: {application_id: $application_id}}
    }'
    jq -nc --arg application_id "$application_id" --arg requirement_id "$requirement_id" \
      --argjson id "$((base_id + 1))" '{
      jsonrpc: "2.0", id: $id, method: "tools/call",
      params: {name: "canisend_requirement_show", arguments: {
        application_id: $application_id, requirement_id: $requirement_id
      }}
    }'
    jq -nc --arg application_id "$application_id" --argjson id "$((base_id + 2))" '{
      jsonrpc: "2.0", id: $id, method: "tools/call",
      params: {name: "canisend_plan_show", arguments: {application_id: $application_id}}
    }'
    jq -nc --arg application_id "$application_id" --argjson id "$((base_id + 3))" '{
      jsonrpc: "2.0", id: $id, method: "tools/call",
      params: {name: "canisend_deliverable_list", arguments: {application_id: $application_id}}
    }'
  done
  jq -nc --arg application_id "$generic_id" '{
    jsonrpc: "2.0", id: 21, method: "tools/call",
    params: {name: "canisend_deliverable_show", arguments: {
      application_id: $application_id,
      deliverable_id: "019f2f55-7c00-7000-8000-000000000999"
    }}
  }'
  jq -nc --arg application_id "$generic_id" --arg requirement_id "$generic_requirement_id" '{
    jsonrpc: "2.0", id: 22, method: "tools/call",
    params: {name: "canisend_requirement_confirm_preview", arguments: {
      application_id: $application_id,
      expected_revision: 1,
      decisions: [{requirement_id: $requirement_id, decision: "confirm"}]
    }}
  }'
} > "$smoke_root/requests.jsonl"

if ! "$binary" --workspace "$workspace" mcp serve \
  < "$smoke_root/requests.jsonl" \
  > "$smoke_root/responses.jsonl"; then
  echo "Agent v4 MCP smoke: server failed" >&2
  exit 1
fi

if ! jq -s -e '
  . as $responses |
  (map(select(.id == 1))[0].result.protocolVersion == "2025-11-25") and
  (map(select(.id == 2))[0].result.tools | length == 44) and
  (map(select(.id == 2))[0].result.tools | all(.[]; .outputSchema.type == "object")) and
  (map(select(.id == 2))[0].result.tools | map(.name) | sort == [
    "canisend_application_list",
    "canisend_application_pack_show",
    "canisend_application_show",
    "canisend_deliverable_audit",
    "canisend_deliverable_draft_commit",
    "canisend_deliverable_draft_preview",
    "canisend_deliverable_list",
    "canisend_deliverable_revise_commit",
    "canisend_deliverable_revise_preview",
    "canisend_deliverable_show",
    "canisend_evidence_association_commit",
    "canisend_evidence_association_list",
    "canisend_evidence_association_preview",
    "canisend_evidence_confirm_commit",
    "canisend_evidence_confirm_preview",
    "canisend_export_list",
    "canisend_export_prepare_commit",
    "canisend_export_prepare_preview",
    "canisend_export_show",
    "canisend_local_task_draft_preview",
    "canisend_plan_confirm_commit",
    "canisend_plan_confirm_preview",
    "canisend_plan_propose_commit",
    "canisend_plan_propose_preview",
    "canisend_plan_show",
    "canisend_profile_association_commit",
    "canisend_profile_association_list",
    "canisend_profile_association_preview",
    "canisend_profile_source_list",
    "canisend_requirement_confirm_commit",
    "canisend_requirement_confirm_preview",
    "canisend_requirement_extract_commit",
    "canisend_requirement_extract_preview",
    "canisend_requirement_list",
    "canisend_requirement_revise_commit",
    "canisend_requirement_revise_preview",
    "canisend_requirement_show",
    "canisend_review_disposition_commit",
    "canisend_review_disposition_preview",
    "canisend_review_inspect",
    "canisend_source_revise_commit",
    "canisend_source_revise_preview",
    "canisend_workspace_check",
    "canisend_workspace_status"
  ]) and
  (map(select(.id == 2))[0].result.tools |
    all(.[];
      (if (.name | endswith("_commit")) then
        .annotations.readOnlyHint == false and
        .annotations.destructiveHint == true and
        .annotations.idempotentHint == false
      elif (.name | endswith("_preview")) then
        .annotations.readOnlyHint == true and
        .annotations.destructiveHint == false and
        .annotations.idempotentHint == false
      else
        .annotations.readOnlyHint == true and
        .annotations.destructiveHint == false and
        .annotations.idempotentHint == true
      end) and
      .annotations.openWorldHint == false)) and
  (map(select(.id == 3))[0].result.structuredContent.operation == "workspace.status") and
  (map(select(.id == 3))[0].result.structuredContent.data.status.workspace_format ==
    "canisend.workspace/v4") and
  ((map(select(.id == 3 or .id == 4)) | tostring |
    contains("MCP-V4-GENERIC-PRIVATE-SENTINEL")) | not) and
  ((map(select(.id == 3 or .id == 4)) | tostring |
    contains("MCP-V4-ACADEMIC-PRIVATE-SENTINEL")) | not) and
  (map(select(.id == 4))[0].result.structuredContent.data.check.ok == true) and
  (map(select(.id == 5))[0].result.structuredContent.data | length == 2) and
  (map(select(.id == 6))[0] | tostring |
    contains("MCP-V4-GENERIC-PRIVATE-SENTINEL")) and
  ((map(select(.id == 6))[0] | tostring |
    contains("MCP-V4-ACADEMIC-PRIVATE-SENTINEL")) | not) and
  (map(select(.id == 7))[0] | tostring |
    contains("MCP-V4-ACADEMIC-PRIVATE-SENTINEL")) and
  ((map(select(.id == 7))[0] | tostring |
    contains("MCP-V4-GENERIC-PRIVATE-SENTINEL")) | not) and
  (map(select(.id == 6))[0].result.structuredContent.data.snapshot.pack.id ==
    "org.canisend.generic-application") and
  (map(select(.id == 7))[0].result.structuredContent.data.snapshot.pack.id ==
    "org.canisend.academic-job") and
  (map(select(.id == 8))[0].result.structuredContent.operation ==
    "profile-source.list") and
  (map(select(.id == 8))[0].result.structuredContent.data.sources | length == 1) and
  ((map(select(.id == 8))[0] | tostring |
    contains("MCP-V4-PROFILE-PRIVATE-SENTINEL")) | not) and
  (map(select(.id == 9))[0].result.structuredContent.operation ==
    "profile.association.list") and
  ((map(select(.id == 9))[0] | tostring |
    contains("MCP-V4-PROFILE-PRIVATE-SENTINEL")) | not) and
  (map(select(.id == 10))[0].result.structuredContent.operation ==
    "evidence.association.list") and
  (map(select(.id == 11))[0].result.structuredContent.preview_token |
    startswith("apv1_")) and
  (map(select(.id == 11))[0].result.structuredContent.preview.operation ==
    "profile.association.preview") and
  (map(select(.id == 11))[0].result.structuredContent.preview.data.requires_private_read == true) and
  ((map(select(.id == 11))[0] | tostring |
    contains("MCP-V4-PROFILE-PRIVATE-SENTINEL")) | not) and
  (map(select(.id == 12))[0].error.code == -32602) and
  (map(select(.id == 12))[0].error.message == "tool not found")
  and
  ([13, 17] | all(.[]; . as $id |
    ($responses | map(select(.id == $id))[0].result.structuredContent.operation == "requirement.list") and
    ($responses | map(select(.id == $id))[0].result.structuredContent.data.requirements | length == 1))) and
  ([14, 18] | all(.[]; . as $id |
    ($responses | map(select(.id == $id))[0].result.structuredContent.operation == "requirement.show"))) and
  ([15, 19] | all(.[]; . as $id |
    ($responses | map(select(.id == $id))[0].result.structuredContent.operation == "plan.show") and
    ($responses | map(select(.id == $id))[0].result.structuredContent.status == "not-created"))) and
  ([16, 20] | all(.[]; . as $id |
    ($responses | map(select(.id == $id))[0].result.structuredContent.operation == "deliverable.list") and
    ($responses | map(select(.id == $id))[0].result.structuredContent.data.deliverables | length == 0))) and
  ($responses | map(select(.id == 21))[0].error.code == -32602)
  and
  (map(select(.id == 22))[0].result.structuredContent.preview.operation ==
    "requirement.confirm.preview") and
  (map(select(.id == 22))[0].result.structuredContent.preview_token |
    startswith("apv1_"))
' "$smoke_root/responses.jsonl" >/dev/null; then
  echo "Agent v4 MCP smoke: response assertion failed" >&2
  jq -sc '
    map({
      id,
      is_error: (.result.isError // null),
      error_code: (.error.data.code // null),
      operation: (.result.structuredContent.operation // null)
    })
  ' "$smoke_root/responses.jsonl" >&2 || true
  exit 1
fi

start_mcp_session() {
  local server="$1" root="$2" session_dir="$3"
  local request_fifo response_fifo
  mcp_stderr="$session_dir/dynamic-mcp.stderr"
  if command -v cygpath >/dev/null 2>&1; then
    # The simple command form also parses on macOS Bash 3, which uses FIFOs below.
    coproc "$server" --workspace "$root" mcp serve 2> "$mcp_stderr"
    mcp_pid="$COPROC_PID"
    exec 3>&${COPROC[1]}-
    exec 4<&${COPROC[0]}-
  else
    request_fifo="$session_dir/dynamic-mcp.requests"
    response_fifo="$session_dir/dynamic-mcp.responses"
    mkfifo "$request_fifo" "$response_fifo"
    "$server" --workspace "$root" mcp serve \
      < "$request_fifo" \
      > "$response_fifo" \
      2> "$mcp_stderr" &
    mcp_pid="$!"
    exec 3> "$request_fifo"
    exec 4< "$response_fifo"
  fi
  mcp_fds_open=true

  mcp_request "$(
    jq -nc '{
      jsonrpc: "2.0",
      id: 100,
      method: "initialize",
      params: {
        protocolVersion: "2025-11-25",
        capabilities: {elicitation: {form: {}}},
        clientInfo: {name: "canisend-packaged-lifecycle", version: "1.0"}
      }
    }'
  )"
  if ! jq -e '.result.protocolVersion == "2025-11-25"' \
    <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: dynamic lifecycle initialization failed" >&2
    jq -c . <<< "$MCP_RESPONSE" >&2 || true
    exit 1
  fi
  printf '%s\n' \
    '{"jsonrpc":"2.0","method":"notifications/initialized"}' >&3
}

finish_mcp_session() {
  exec 3>&-
  if ! wait "$mcp_pid"; then
    echo "Agent v4 MCP smoke: dynamic MCP server failed" >&2
    sed -n '1,120p' "$mcp_stderr" >&2
    exit 1
  fi
  exec 4<&-
  mcp_fds_open=false
  mcp_pid=""
}

start_mcp_session "$binary" "$workspace" "$smoke_root"

# Create real source-bound Evidence through the public guarded API, not database fixture writes.
evidence_arguments="$(
  jq -nc --arg application_id "$generic_id" \
    --slurpfile imported "$smoke_root/profile-source-import.json" \
    --rawfile quote "$profile_source" '
    $imported[0].data as $data | {
      application_id: $application_id,
      profile_source: {id: $data.source.id, revision: $data.source.revision,
        sha256: $data.source.original.sha256},
      proposals: {profile_revision: $data.profile_revision, proposals: [{
        kind: "other", summary: "Synthetic identity, contact and cross-domain programme",
        source_quote: $quote,
        source_span: {source: $data.source.normalized_text, start_byte: 0,
          end_byte: ($quote | utf8bytelength)},
        sensitivity: "private-local"
      }]},
      request_private_read: true
    }'
)"
mcp_tool_call "canisend_evidence_confirm_preview" "$evidence_arguments"
assert_mcp_operation "evidence.confirm.preview"
capture_preview_binding
mcp_tool_call "canisend_evidence_confirm_commit" "$(
  jq -nc --arg application_id "$generic_id" --arg preview_token "$MCP_PREVIEW_TOKEN" \
    --arg preview_sha256 "$MCP_PREVIEW_SHA256" '{
      application_id: $application_id, preview_token: $preview_token,
      preview_sha256: $preview_sha256, request_confirmation: true, request_private_read: true
    }'
)"
assert_mcp_operation "evidence.confirm.commit"
mcp_tool_call "canisend_evidence_association_list" "$(
  jq -nc --arg application_id "$generic_id" '{application_id: $application_id}'
)"
assert_mcp_operation "evidence.association.list"
jq -e '.result.structuredContent.data.associations == []
  and (.result.structuredContent.data.evidence | length) == 1' <<< "$MCP_RESPONSE" >/dev/null
confirmed_evidence="$(jq -ec '.result.structuredContent.data.evidence[0].evidence' <<< "$MCP_RESPONSE")"

qualify_application_lifecycle() {
  local label="$1"
  local application_id="$2"
  local original_requirement_id="$3"
  local source_reference="$4"
  local source_text="$5"
  local category="$6"
  local extracted_statement="$7"
  local valid_plan="$8"
  local drafts="$9"
  local expected_deliverable_count="${10}"
  local expected_pack="${11}"
  local invalid_kind="${12}"
  local private_marker="${13}"
  local start_byte end_byte arguments
  local extracted_requirement_id preview_token preview_sha256
  local local_task_id local_task_generation local_task_lease local_candidate_sha256

  mcp_tool_call "canisend_application_pack_show" "$(
    jq -nc --arg application_id "$application_id" '{application_id: $application_id}'
  )"
  assert_mcp_operation "application.pack.show"
  jq -e --arg pack "$expected_pack" --argjson plan "$valid_plan" '
    .result.structuredContent.data | .id == $pack and
    all(.deliverables.kinds[]; . as $kind |
      ($plan | map(select(.kind == $kind.id)) | length) >= $kind.minimum)
  ' <<< "$MCP_RESPONSE" >/dev/null

  mcp_tool_call "canisend_evidence_association_preview" "$(
    jq -nc --arg application_id "$application_id" --argjson evidence "$confirmed_evidence" '{
      application_id: $application_id, evidence: $evidence, change: "associate"
    }'
  )"
  assert_mcp_operation "evidence.association.preview"
  capture_preview_binding
  mcp_tool_call "canisend_evidence_association_commit" "$(
    jq -nc --arg application_id "$application_id" --arg preview_token "$MCP_PREVIEW_TOKEN" \
      --arg preview_sha256 "$MCP_PREVIEW_SHA256" '{
        application_id: $application_id, preview_token: $preview_token,
        preview_sha256: $preview_sha256, request_confirmation: true, request_private_read: true
      }'
  )"
  assert_mcp_operation "evidence.association.commit"

  start_byte="$(
    jq -nr \
      --arg source_text "$source_text" \
      --arg statement "$extracted_statement" \
      '$source_text | index($statement)'
  )"
  if [[ ! "$start_byte" =~ ^[0-9]+$ ]]; then
    echo "Agent v4 MCP smoke: extraction statement is not in $label source" >&2
    exit 1
  fi
  end_byte=$((start_byte + ${#extracted_statement}))

  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --argjson source "$source_reference" \
      --arg category "$category" \
      --arg statement "$extracted_statement" \
      --argjson start_byte "$start_byte" \
      --argjson end_byte "$end_byte" \
      '{
        application_id: $application_id,
        expected_revision: 1,
        source: $source,
        requirements: [{
          category: $category,
          statement: $statement,
          priority: "recommended",
          start_byte: $start_byte,
          end_byte: $end_byte
        }],
        request_private_read: false
      }'
  )"
  mcp_tool_call "canisend_requirement_extract_preview" "$arguments"
  assert_mcp_operation "requirement.extract.preview"
  capture_preview_binding
  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg preview_token "$MCP_PREVIEW_TOKEN" \
      --arg preview_sha256 "$MCP_PREVIEW_SHA256" \
      '{
        application_id: $application_id,
        preview_token: $preview_token,
        preview_sha256: $preview_sha256,
        request_confirmation: true,
        request_private_read: false
      }'
  )"
  mcp_tool_call "canisend_requirement_extract_commit" "$arguments"
  assert_mcp_operation "requirement.extract.commit"
  extracted_requirement_id="$(
    jq -er '.result.structuredContent.data.snapshot.requirements[1].id' \
      <<< "$MCP_RESPONSE"
  )"

  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg original_requirement_id "$original_requirement_id" \
      --arg extracted_requirement_id "$extracted_requirement_id" \
      '{
        application_id: $application_id,
        expected_revision: 2,
        decisions: [
          {requirement_id: $original_requirement_id, decision: "confirm"},
          {requirement_id: $extracted_requirement_id, decision: "confirm"}
        ]
      }'
  )"
  mcp_tool_call "canisend_requirement_confirm_preview" "$arguments"
  assert_mcp_operation "requirement.confirm.preview"
  capture_preview_binding
  preview_token="$MCP_PREVIEW_TOKEN"
  preview_sha256="$MCP_PREVIEW_SHA256"

  if [[ "$label" == "academic" ]]; then
    arguments="$(
      jq -nc \
        --arg application_id "$application_id" \
        --arg preview_token "$preview_token" \
        --arg preview_sha256 "$preview_sha256" \
        '{
          application_id: $application_id,
          preview_token: $preview_token,
          preview_sha256: $preview_sha256,
          request_confirmation: false
        }'
    )"
    mcp_tool_call "canisend_requirement_confirm_commit" "$arguments"
    assert_mcp_failure
    mcp_tool_call "canisend_requirement_confirm_preview" "$(
      jq -nc \
        --arg application_id "$application_id" \
        --arg original_requirement_id "$original_requirement_id" \
        --arg extracted_requirement_id "$extracted_requirement_id" \
        '{
          application_id: $application_id,
          expected_revision: 2,
          decisions: [
            {requirement_id: $original_requirement_id, decision: "confirm"},
            {requirement_id: $extracted_requirement_id, decision: "confirm"}
          ]
        }'
    )"
    assert_mcp_operation "requirement.confirm.preview"
    capture_preview_binding
  else
    mcp_tool_call "canisend_requirement_confirm_preview" "$arguments"
    assert_mcp_operation "requirement.confirm.preview"
    capture_preview_binding
  fi

  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg preview_token "$MCP_PREVIEW_TOKEN" \
      --arg preview_sha256 "$MCP_PREVIEW_SHA256" \
      '{
        application_id: $application_id,
        preview_token: $preview_token,
        preview_sha256: $preview_sha256,
        request_confirmation: true
      }'
  )"
  mcp_tool_call "canisend_requirement_confirm_commit" "$arguments"
  assert_mcp_operation "requirement.confirm.commit"
  if ! jq -e '.result.structuredContent.data.snapshot.application.revision == 3' \
    <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: $label Requirement commit has the wrong revision" >&2
    exit 1
  fi
  mcp_tool_call "canisend_requirement_confirm_commit" "$arguments"
  assert_mcp_failure

  if [[ "$label" == "generic" ]]; then
    arguments="$(
      jq -nc \
        --arg application_id "$application_id" \
        --arg preview_token "$preview_token" \
        --arg preview_sha256 "$preview_sha256" \
        '{
          application_id: $application_id,
          preview_token: $preview_token,
          preview_sha256: $preview_sha256,
          request_confirmation: true
        }'
    )"
    mcp_tool_call "canisend_requirement_confirm_commit" "$arguments"
    assert_mcp_failure
  fi

  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg invalid_kind "$invalid_kind" \
      '{
        application_id: $application_id,
        expected_revision: 3,
        decision: "proceed",
        deliverables: [{
          kind: $invalid_kind,
          disposition: "required",
          rationale: "Cross-Pack kind must fail",
          constraints: [],
          execution_mode: "host-agent"
        }]
      }'
  )"
  mcp_tool_call "canisend_plan_propose_preview" "$arguments"
  assert_mcp_failure

  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --argjson deliverables "$valid_plan" \
      '{
        application_id: $application_id,
        expected_revision: 3,
        decision: "proceed",
        deliverables: $deliverables
      }'
  )"
  mcp_tool_call "canisend_plan_propose_preview" "$arguments"
  assert_mcp_operation "plan.propose.preview"
  capture_preview_binding
  if [[ "$label" == "generic" ]]; then
    arguments="$(
      jq -nc \
        --arg application_id "$academic_id" \
        --arg preview_token "$MCP_PREVIEW_TOKEN" \
        --arg preview_sha256 "$MCP_PREVIEW_SHA256" \
        '{
          application_id: $application_id,
          preview_token: $preview_token,
          preview_sha256: $preview_sha256,
          request_confirmation: true
        }'
    )"
    mcp_tool_call "canisend_plan_propose_commit" "$arguments"
    assert_mcp_failure
    arguments="$(
      jq -nc \
        --arg application_id "$application_id" \
        --argjson deliverables "$valid_plan" \
        '{
          application_id: $application_id,
          expected_revision: 3,
          decision: "proceed",
          deliverables: $deliverables
        }'
    )"
    mcp_tool_call "canisend_plan_propose_preview" "$arguments"
    assert_mcp_operation "plan.propose.preview"
    capture_preview_binding
  fi
  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg preview_token "$MCP_PREVIEW_TOKEN" \
      --arg preview_sha256 "$MCP_PREVIEW_SHA256" \
      '{
        application_id: $application_id,
        preview_token: $preview_token,
        preview_sha256: $preview_sha256,
        request_confirmation: true
      }'
  )"
  mcp_tool_call "canisend_plan_propose_commit" "$arguments"
  assert_mcp_operation "plan.propose.commit"

  arguments="$(
    jq -nc --arg application_id "$application_id" '{
      application_id: $application_id,
      expected_revision: 4
    }'
  )"
  mcp_tool_call "canisend_plan_confirm_preview" "$arguments"
  assert_mcp_operation "plan.confirm.preview"
  capture_preview_binding
  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg preview_token "$MCP_PREVIEW_TOKEN" \
      --arg preview_sha256 "$MCP_PREVIEW_SHA256" \
      '{
        application_id: $application_id,
        preview_token: $preview_token,
        preview_sha256: $preview_sha256,
        request_confirmation: true
      }'
  )"
  mcp_tool_call "canisend_plan_confirm_commit" "$arguments"
  assert_mcp_operation "plan.confirm.commit"

  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --argjson deliverables "$drafts" \
      '{
        application_id: $application_id,
        expected_revision: 5,
        deliverables: $deliverables
      }'
  )"
  if [[ "$label" == "generic" ]]; then
    jq 'del(.application_id)' <<< "$arguments" > "$smoke_root/candidates/generic-local-draft.json"
    "$binary" --workspace "$workspace" local-task prepare \
      --application "$application_id" --expected-revision 5 --json \
      > "$smoke_root/generic-local-task-prepared.json"
    local_task_id="$(jq -er '.data.id' "$smoke_root/generic-local-task-prepared.json")"
    local_task_generation="$(jq -er '.data.generation' "$smoke_root/generic-local-task-prepared.json")"
    "$binary" --workspace "$workspace" local-task claim \
      --task "$local_task_id" --expected-generation "$local_task_generation" --json \
      > "$smoke_root/generic-local-task-claimed.json"
    local_task_generation="$(jq -er '.data.generation' "$smoke_root/generic-local-task-claimed.json")"
    local_task_lease="$(jq -er '.data.lease_id' "$smoke_root/generic-local-task-claimed.json")"
    "$binary" --workspace "$workspace" local-task submit \
      --task "$local_task_id" --expected-generation "$local_task_generation" \
      --lease "$local_task_lease" --candidate "$smoke_root/candidates/generic-local-draft.json" --json \
      > "$smoke_root/generic-local-task-submitted.json"
    local_task_generation="$(jq -er '.data.generation' "$smoke_root/generic-local-task-submitted.json")"
    local_candidate_sha256="$(jq -er '.data.candidate_sha256' "$smoke_root/generic-local-task-submitted.json")"
    arguments="$(jq -nc --arg application_id "$application_id" --arg task_id "$local_task_id" \
      --argjson expected_generation "$local_task_generation" --arg candidate_sha256 "$local_candidate_sha256" '{
        application_id: $application_id, task_id: $task_id, expected_generation: $expected_generation,
        candidate_sha256: $candidate_sha256, request_private_read: false
      }')"
    mcp_tool_call "canisend_local_task_draft_preview" "$arguments"
    assert_mcp_failure
    if [[ "$MCP_RESPONSE" == *"$private_marker"* ]]; then
      echo "Agent v4 MCP smoke: denied local candidate preview leaked private content" >&2
      exit 1
    fi
    arguments="$(jq -c '.request_private_read = true' <<< "$arguments")"
    mcp_tool_call "canisend_local_task_draft_preview" "$arguments"
    assert_mcp_operation "local-task.draft.preview"
  else
    mcp_tool_call "canisend_deliverable_draft_preview" "$arguments"
    assert_mcp_operation "deliverable.draft.preview"
  fi
  capture_preview_binding
  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg preview_token "$MCP_PREVIEW_TOKEN" \
      --arg preview_sha256 "$MCP_PREVIEW_SHA256" \
      '{
        application_id: $application_id,
        preview_token: $preview_token,
        preview_sha256: $preview_sha256,
        request_confirmation: true
      }'
  )"
  mcp_tool_call "canisend_deliverable_draft_commit" "$arguments"
  assert_mcp_operation "deliverable.draft.commit"
  if [[ "$label" == "generic" ]]; then
    printf '%s\n' "$MCP_RESPONSE" > "$smoke_root/generic-local-task-draft-commit.json"
    "$binary" --workspace "$workspace" local-task show --task "$local_task_id" --json \
      > "$smoke_root/generic-local-task-committed.json"
    jq -e --slurpfile commit "$smoke_root/generic-local-task-draft-commit.json" \
      --argjson submitted_generation "$local_task_generation" --arg candidate_sha256 "$local_candidate_sha256" '
      .data as $task | $commit[0].result.structuredContent.data as $commit |
      $task.state == "committed" and $task.generation == ($submitted_generation + 1) and
      $task.candidate_sha256 == $candidate_sha256 and
      $task.committed_application.id == $commit.snapshot.application.id and
      $task.committed_application.expected_revision == $commit.snapshot.application.revision and
      $task.committed_application.snapshot_sha256 == $commit.snapshot_sha256 and
      $task.committed_application.pack == $task.application.pack
    ' "$smoke_root/generic-local-task-committed.json" >/dev/null
  fi
  if ! jq -e \
    --argjson expected_deliverable_count "$expected_deliverable_count" '
      .result.structuredContent.data.snapshot.application.revision == 6
      and (.result.structuredContent.data.snapshot.deliverables | length) ==
        $expected_deliverable_count
      and (.result.structuredContent.data.snapshot.deliverables |
        all(.[]; (.evidence_inputs | length) > 0))
    ' <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: $label draft result is incomplete" >&2
    exit 1
  fi

  arguments="$(
    jq -nc --arg application_id "$application_id" '{
      application_id: $application_id,
      request_private_read: false
    }'
  )"
  mcp_tool_call "canisend_deliverable_audit" "$arguments"
  assert_mcp_failure
  if [[ "$MCP_RESPONSE" == *"$private_marker"* ]]; then
    echo "Agent v4 MCP smoke: denied $label audit leaked private content" >&2
    exit 1
  fi

  arguments="$(
    jq -nc --arg application_id "$application_id" '{
      application_id: $application_id,
      request_private_read: true
    }'
  )"
  mcp_tool_call "canisend_deliverable_audit" "$arguments"
  assert_mcp_operation "deliverable.audit"
  if [[ "$MCP_RESPONSE" != *"$private_marker"* ]]; then
    echo "Agent v4 MCP smoke: approved $label audit omitted private content" >&2
    exit 1
  fi

  arguments="$(
    jq -nc --arg application_id "$application_id" '{
      application_id: $application_id,
      request_private_read: false
    }'
  )"
  mcp_tool_call "canisend_review_inspect" "$arguments"
  assert_mcp_failure
  if [[ "$MCP_RESPONSE" == *"$private_marker"* ]]; then
    echo "Agent v4 MCP smoke: denied $label review leaked private content" >&2
    exit 1
  fi

  arguments="$(
    jq -nc --arg application_id "$application_id" '{
      application_id: $application_id,
      request_private_read: true
    }'
  )"
  mcp_tool_call "canisend_review_inspect" "$arguments"
  assert_mcp_operation "review.inspect"
  if [[ "$MCP_RESPONSE" != *"$private_marker"* ]]; then
    echo "Agent v4 MCP smoke: approved $label review omitted private content" >&2
    exit 1
  fi

  arguments="$(
    jq -nc --arg application_id "$application_id" '{
      application_id: $application_id,
      expected_revision: 6,
      request_private_read: true
    }'
  )"
  mcp_tool_call "canisend_review_disposition_preview" "$arguments"
  assert_mcp_operation "review.disposition.preview"
  capture_preview_binding
  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg preview_token "$MCP_PREVIEW_TOKEN" \
      --arg preview_sha256 "$MCP_PREVIEW_SHA256" \
      '{
        application_id: $application_id,
        preview_token: $preview_token,
        preview_sha256: $preview_sha256,
        request_confirmation: true,
        request_private_read: true
      }'
  )"
  mcp_tool_call "canisend_review_disposition_commit" "$arguments"
  assert_mcp_operation "review.disposition.commit"

  qualify_export "$label" "$application_id" "$smoke_root"

  arguments="$(
    jq -nc --arg application_id "$application_id" '{application_id: $application_id}'
  )"
  mcp_tool_call "canisend_application_show" "$arguments"
  assert_mcp_operation "application.show"
  if ! jq -e \
    --arg expected_pack "$expected_pack" \
    --argjson expected_deliverable_count "$expected_deliverable_count" '
      .result.structuredContent.data.snapshot.application.revision == 7
      and .result.structuredContent.data.snapshot.pack.id == $expected_pack
      and .result.structuredContent.data.snapshot.plan.state == "confirmed"
      and (.result.structuredContent.data.snapshot.requirements | length) == 2
      and (.result.structuredContent.data.snapshot.requirements |
        all(.[]; .confirmation == "confirmed"))
      and (.result.structuredContent.data.snapshot.deliverables | length) ==
        $expected_deliverable_count
    ' <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: $label final snapshot failed parity assertions" >&2
    jq -c . <<< "$MCP_RESPONSE" >&2 || true
    exit 1
  fi
  printf '%s\n' "$MCP_RESPONSE" > "$smoke_root/$label-lifecycle-final.json"
}

qualify_export() {
  local label="$1" application_id="$2" output="$3" expected="${4:-}"
  local arguments revision=7 expected_count="${5:-1}"
  if [[ -n "$expected" ]]; then
    revision="$(jq -er '.result.structuredContent.data.snapshot.application.revision' "$expected")"
  fi
  local export_destination="applications/$application_id/exports/$label-smoke"
  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg destination "$export_destination" --argjson revision "$revision" \
      '{
        application_id: $application_id,
        expected_revision: $revision,
        destination: $destination,
        request_private_export: true
      }'
  )"
  mcp_tool_call "canisend_export_prepare_preview" "$arguments"
  assert_mcp_operation "export.prepare.preview"
  if [[ -n "$expected" ]]; then
    if [[ "$mcp_confirmed" != true ]] || ! jq -e --slurpfile old "$expected" '
      $old[0].result.structuredContent.data as $stored |
      .result.structuredContent.preview.data.context |
      .pack == $stored.snapshot.pack and .snapshot_sha256 == $stored.snapshot_sha256
    ' <<< "$MCP_RESPONSE" >/dev/null; then
      echo "Agent v4 MCP smoke: $label export preview lacks fresh consent or exact binding" >&2
      exit 1
    fi
  fi
  capture_preview_binding
  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg preview_token "$MCP_PREVIEW_TOKEN" \
      --arg preview_sha256 "$MCP_PREVIEW_SHA256" \
      '{
        application_id: $application_id,
        preview_token: $preview_token,
        preview_sha256: $preview_sha256,
        request_confirmation: true,
        request_private_export: true
      }'
  )"
  mcp_tool_call "canisend_export_prepare_commit" "$arguments"
  assert_mcp_operation "export.prepare.commit"
  if [[ -n "$expected" && "$mcp_confirmed" != true ]]; then
    echo "Agent v4 MCP smoke: $label re-export lacked a fresh confirmation" >&2
    exit 1
  fi
  if ! jq -e '
      .result.structuredContent.data.render.submission_performed == false
      and (.result.structuredContent.data.render.documents | length) > 0
    ' <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: $label export receipt is incomplete" >&2
    exit 1
  fi

  arguments="$(
    jq -nc --arg application_id "$application_id" '{application_id: $application_id}'
  )"
  mcp_tool_call "canisend_export_list" "$arguments"
  assert_mcp_operation "export.list"
  if ! jq -e --argjson count "$expected_count" '.result.structuredContent.data.exports | length == $count' \
    <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: $label export list is incomplete" >&2
    exit 1
  fi

  arguments="$(
    jq -nc \
      --arg application_id "$application_id" \
      --arg destination "$export_destination" \
      '{application_id: $application_id, destination: $destination}'
  )"
  mcp_tool_call "canisend_export_show" "$arguments"
  assert_mcp_operation "export.show"
  if ! jq -e '
      .result.structuredContent.data.manifest.submission_performed == false
      and (.result.structuredContent.data.manifest.documents | length) > 0
    ' <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: $label export verification is incomplete" >&2
    exit 1
  fi
  if [[ -n "$expected" ]] && ! jq -e --slurpfile old "$expected" '
    $old[0].result.structuredContent.data as $stored |
    .result.structuredContent.data.manifest |
    .application_id == $stored.snapshot.application.id
    and .application_revision == $stored.snapshot.application.revision
    and .snapshot_sha256 == $stored.snapshot_sha256
    and .pack == $stored.snapshot.pack
    and (.documents | length) == ($stored.snapshot.deliverables | length)
  ' <<< "$MCP_RESPONSE" >/dev/null; then
    echo "Agent v4 MCP smoke: $label verified re-export differs from the approved snapshot" >&2
    exit 1
  fi
  printf '%s\n' "$MCP_RESPONSE" > "$output/$label-export-final.json"
}

generic_plan='[{
  "kind": "primary-document",
  "disposition": "required",
  "rationale": "Required by the reviewed generic source",
  "constraints": [],
  "execution_mode": "host-agent"
}]'
generic_drafts='[{
  "kind": "primary-document",
  "title": "Reviewed project narrative",
  "media_type": "text/markdown",
  "content": "PRIVATE-MCP-GENERIC-DELIVERABLE: MCP-V4-PROFILE-PRIVATE-SENTINEL managed a cross-domain programme."
}]'
academic_plan='[
  {
    "kind": "cover-letter",
    "disposition": "required",
    "rationale": "Required by the academic Pack",
    "constraints": [],
    "execution_mode": "host-agent"
  },
  {
    "kind": "cv",
    "disposition": "required",
    "rationale": "Required by the reviewed academic source",
    "constraints": [],
    "execution_mode": "host-agent"
  }
]'
academic_drafts='[
  {
    "kind": "cover-letter",
    "title": "Reviewed academic cover letter",
    "media_type": "text/markdown",
    "content": "PRIVATE-MCP-ACADEMIC-COVER-LETTER: MCP-V4-PROFILE-PRIVATE-SENTINEL managed a cross-domain programme."
  },
  {
    "kind": "cv",
    "title": "Reviewed academic CV",
    "media_type": "text/markdown",
    "content": "PRIVATE-MCP-ACADEMIC-CV: MCP-V4-PROFILE-PRIVATE-SENTINEL managed a cross-domain programme."
  }
]'

# Use the actual confirmed revision from this isolated fixture. The Pack validators must
# exercise sourced identity and body text, rather than silently approving legacy Markdown.
structured_drafts() {
  jq -c --argjson evidence "$confirmed_evidence" --argjson academic "$1" '
    def fact($text): {text: $text, role: "evidence-bound", evidence: [$evidence], requirements: []};
    map(.media_type = "application/vnd.canisend.deliverable+json" |
      .content = ({
        format: "canisend.deliverable-document/v3",
        fields: (if $academic then [
          {key: "candidate-name", value: fact("MCP Fixture Candidate")},
          {key: "email", value: fact("mcp-fixture@candidate.invalid")}
        ] else [] end),
        sections: [{id: "body", heading: null, body: fact(.content)}],
        unresolved_fields: []
      } | tojson))'
}
generic_drafts="$(structured_drafts false <<< "$generic_drafts")"
academic_drafts="$(structured_drafts true <<< "$academic_drafts")"

qualify_application_lifecycle \
  generic \
  "$generic_id" \
  "$generic_requirement_id" \
  "$generic_source" \
  "$generic_source_text" \
  format \
  "project narrative" \
  "$generic_plan" \
  "$generic_drafts" \
  1 \
  org.canisend.generic-application \
  cv \
  PRIVATE-MCP-GENERIC
qualify_application_lifecycle \
  academic \
  "$academic_id" \
  "$academic_requirement_id" \
  "$academic_source" \
  "$academic_source_text" \
  qualification \
  "academic CV" \
  "$academic_plan" \
  "$academic_drafts" \
  2 \
  org.canisend.academic-job \
  primary-document \
  PRIVATE-MCP-ACADEMIC

finish_mcp_session

"$binary" --workspace "$workspace" workspace check --json \
  | jq -e '.ok == true and .data.ok == true' >/dev/null
"$binary" --workspace "$workspace" workspace backup "$backup" --json \
  | jq -e '.ok == true and .operation == "workspace.backup.commit"' >/dev/null
"$binary" workspace restore "$backup" "$restored" --json \
  | jq -e '
      .ok == true
      and .operation == "workspace.restore.commit"
      and .data.application_count == 2
    ' >/dev/null
"$binary" --workspace "$restored" workspace status --json \
  | jq -e '
      .ok == true
      and .data.workspace_format == "canisend.workspace/v4"
      and .data.application_count == 2
    ' >/dev/null
"$binary" --workspace "$restored" application list --json \
  | jq -e '.ok == true and (.data | length) == 2' >/dev/null
"$binary" --workspace "$restored" workspace check --json \
  | jq -e '.ok == true and .data.ok == true' >/dev/null

for label in generic academic; do
  application_id="$(
    jq -er '.result.structuredContent.data.snapshot.application.id' \
      "$smoke_root/$label-lifecycle-final.json"
  )"
  # New CLI processes must see the same canonical state after reopen and restore.
  for reopened_workspace in "$workspace" "$restored"; do
    "$binary" --workspace "$reopened_workspace" application show \
      --application "$application_id" --json \
      | jq -e --slurpfile expected "$smoke_root/$label-lifecycle-final.json" '
          .ok == true and .data == $expected[0].result.structuredContent.data
        ' >/dev/null
  done
  "$binary" --workspace "$workspace" export show \
    --application "$application_id" \
    --destination "applications/$application_id/exports/$label-smoke" --json \
    | jq -e --slurpfile expected "$smoke_root/$label-export-final.json" '
        .ok == true and .data.manifest == $expected[0].result.structuredContent.data.manifest
      ' >/dev/null
  # Scoped export directories are derived output, not backup authority. Restored
  # drafts/review state survive above; exporting again needs a fresh consent.
  "$binary" --workspace "$restored" export list --application "$application_id" --json \
    | jq -e '.ok == true and .data.exports == []' >/dev/null
done

# Committed task results and private candidate bytes are canonical backup authority too.
local_task_id="$(jq -er '.data.id' "$smoke_root/generic-local-task-committed.json")"
for reopened_workspace in "$workspace" "$restored"; do
  "$binary" --workspace "$reopened_workspace" local-task show --task "$local_task_id" --json \
    | jq -e --slurpfile expected "$smoke_root/generic-local-task-committed.json" \
      '.ok == true and .data == $expected[0].data' >/dev/null
  if "$binary" --workspace "$reopened_workspace" local-task candidate-show \
    --task "$local_task_id" --json > "$smoke_root/local-candidate-denied.json"; then
    echo "Agent v4 MCP smoke: recovered candidate read bypassed private consent" >&2
    exit 1
  fi
  jq -e '.ok == false and .error.code == "consent.required"' \
    "$smoke_root/local-candidate-denied.json" >/dev/null
  "$binary" --workspace "$reopened_workspace" local-task candidate-show \
    --task "$local_task_id" --confirm-private-read --json \
    | jq -e --slurpfile expected "$smoke_root/candidates/generic-local-draft.json" \
      '.ok == true and .data == $expected[0]' >/dev/null
done

if [[ -n "$upgrade_binary" ]]; then
  # Only the copy recovered from this run's synthetic backup is upgraded.
  upgrade_dir="$smoke_root/upgrade"
  mkdir "$upgrade_dir"
  "$binary" version --json > "$upgrade_dir/before.json"
  "$upgrade_binary" version --json > "$upgrade_dir/after.json"
  "$upgrade_binary" --workspace "$restored" workspace upgrade --json \
    | jq -e '.ok == true and .status == "ready"' >/dev/null
  start_mcp_session "$upgrade_binary" "$restored" "$upgrade_dir"
  for label in generic academic; do
    expected="$smoke_root/$label-lifecycle-final.json"
    application_id="$(jq -er '.result.structuredContent.data.snapshot.application.id' "$expected")"
    qualify_export "$label" "$application_id" "$upgrade_dir" "$expected"
  done
  finish_mcp_session
  "$upgrade_binary" --workspace "$restored" workspace check --json \
    | jq -e '.ok == true and .data.ok == true' >/dev/null
  echo "Agent v4 MCP smoke: restored dual-Pack upgrade and fresh guarded re-export passed"
else
  source "$script_dir/lib/mcp_revision.sh"
  qualify_revisions
fi

summary_inputs=("$smoke_root/generic-lifecycle-final.json" "$smoke_root/academic-lifecycle-final.json")
if [[ -z "$upgrade_binary" ]]; then
  summary_inputs+=("$smoke_root/revisions/generic-approved.json" "$smoke_root/revisions/academic-approved.json")
fi
jq -s '
  def summaries: map(.result.structuredContent.data | {
    application_id: .snapshot.application.id,
    pack: .snapshot.pack,
    revision: .snapshot.application.revision,
    snapshot_sha256,
    plan_state: .snapshot.plan.state,
    deliverable_count: (.snapshot.deliverables | length)
  });
  {
    verification: "automated-protocol-fixture",
    human_host_acceptance: false,
    exact_reopen_and_restore: true,
    committed_task_reopen_and_restore: true,
    private_candidate_reopen_and_restore: true,
    original_export_manifests_verified: true,
    scoped_export_directories_restored: false,
    applications: (.[:2] | summaries)
  } + (if length == 4 then {revised_and_restored: (.[2:] | summaries)} else {} end)
' "${summary_inputs[@]}" > "$smoke_root/acceptance-summary.json"

echo "Agent v4 MCP smoke: ok (guarded dual-Pack lifecycle, exact reopen/restore, and export verification passed; automated fixture only)"
