//! Text presentation for an authorized private read. Keep the stored bytes and JSON intact.

use canisend_contracts::{
    DELIVERABLE_DOCUMENT_MEDIA_TYPE_V3, DeliverableDocumentV3, DeliverableTextRoleV3,
    DeliverableTextV3,
};

pub(super) fn lines(media_type: Option<&str>, content: &str) -> Vec<String> {
    if media_type != Some(DELIVERABLE_DOCUMENT_MEDIA_TYPE_V3) {
        return vec![content.to_owned()];
    }
    let Ok(document) = DeliverableDocumentV3::decode(content.as_bytes()) else {
        return vec![
            "Cannot display this structured draft. Check its format before review.".to_owned(),
        ];
    };
    let mut lines = Vec::new();
    for field in &document.fields {
        lines.push(format!(
            "{}: {}",
            field.key.as_str().replace('-', " "),
            field.value.text
        ));
        lines.push(provenance(&field.value));
    }
    for section in &document.sections {
        if let Some(heading) = &section.heading {
            lines.push(format!("\n### {heading}"));
        }
        lines.push(format!("\n{}", section.body.text));
        lines.push(provenance(&section.body));
    }
    for key in &document.unresolved_fields {
        lines.push(format!("Unresolved field: {key}"));
    }
    lines
}

fn provenance(value: &DeliverableTextV3) -> String {
    match value.role {
        DeliverableTextRoleV3::EvidenceBound if value.evidence.is_empty() => {
            "Missing evidence citation".to_owned()
        }
        DeliverableTextRoleV3::RequirementBound if value.requirements.is_empty() => {
            "Missing requirement citation".to_owned()
        }
        DeliverableTextRoleV3::EvidenceBound => {
            format!("Evidence citations: {}", value.evidence.len())
        }
        DeliverableTextRoleV3::RequirementBound => {
            format!("Requirement citations: {}", value.requirements.len())
        }
        DeliverableTextRoleV3::Intent => "Declared as intent".to_owned(),
        DeliverableTextRoleV3::NonFactual => "Declared as non-factual".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_review_preserves_paragraphs_attribution_and_unresolved_items() {
        let body = "First line\n\n下一段 with literal \\n";
        let content = serde_json::json!({
            "format":"canisend.deliverable-document/v3",
            "fields":[{"key":"project-title","value":{"text":"Pilot","role":"non-factual","evidence":[],"requirements":[]}}],
            "sections":[{"id":"body","heading":"Work","body":{
                "text":body,"role":"evidence-bound","evidence":[],"requirements":[]}}],
            "unresolved_fields":["start-date"]
        }).to_string();
        let text = lines(Some(DELIVERABLE_DOCUMENT_MEDIA_TYPE_V3), &content).join("\n");
        assert!(text.contains("project title: Pilot"));
        assert!(text.contains(&format!("### Work\n\n{body}")));
        assert!(text.contains("Missing evidence citation"));
        assert!(text.contains("Unresolved field: start-date"));
        assert!(!text.contains("canisend.deliverable-document"));
        assert_eq!(lines(Some("text/markdown"), &content), [content]);
        let invalid = lines(Some(DELIVERABLE_DOCUMENT_MEDIA_TYPE_V3), "PRIVATE-INVALID");
        assert!(!invalid.join("").contains("PRIVATE-INVALID"));
    }
}
