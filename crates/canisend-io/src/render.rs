use std::{
    fmt::Write as _,
    sync::LazyLock,
    time::{Duration, Instant},
};

use canisend_contracts::{
    ApplicationPackBindingV3, ArtifactReference, DeliverableRecordV3, DeliverableStateV3,
    DocumentKind, DocumentRecord, Revision,
};
use canisend_core::{RenderError, RenderExecutor, RenderedPdfOutput};
use canisend_resources::{ResourceDescriptor, ResourceId, get};
use thiserror::Error;
use typst_as_lib::{TypstAsLibError, TypstEngine};
use typst_layout::PagedDocument;
use typst_library::{
    foundations::Bytes,
    layout::{Frame, FrameItem},
    text::Font,
};

pub const MAX_TYPST_SOURCE_BYTES: usize = 1024 * 1024;
pub const MAX_RENDER_PDF_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_RENDER_MILLIS: u128 = 10_000;

// Read only embedded, release-pinned data. Font handles share the immutable
// backing bytes, but every render still gets an isolated document and world.
static EMBEDDED_FONTS: LazyLock<Vec<Font>> = LazyLock::new(|| {
    const HAN: &[u8] = include_bytes!("../fonts/CanISendHan-Regular.ttf");
    typst_assets::fonts()
        .chain([HAN])
        .flat_map(|data| Font::iter(Bytes::new(data)))
        .collect()
});

const CROSS_PLATFORM_RENDER_PROBE: &str = r#"
#set page(paper: "a4", margin: 22mm)
#set text(font: "Libertinus Serif", size: 10.5pt)

= CanISend cross-platform acceptance

Unicode: résumé — Ελληνικά — Кириллица — naïve façade — 中文简历。

Mathematics: $ sum_(i=1)^n i = (n(n+1))/2 $ and $ integral_0^1 x^2 dif x = 1/3 $.

#link("https://example.edu/jobs?id=42&lang=en")[https://example.edu/jobs?id=42&lang=en]

- Evidence-backed claim
- Revision-bound citation
  - Nested application detail

#pagebreak()

= Explicit second page

#table(
  columns: (1fr, 1fr),
  [Field], [Value],
  [Runtime], [Rust-native],
  [Renderer], [Embedded Typst],
)
"#;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TypstProjectionError {
    #[error("embedded application document template is not UTF-8")]
    TemplateEncoding,
    #[error("document contains {count} unresolved template field(s)")]
    UnresolvedTemplateFields { count: usize },
    #[error("generated Typst source exceeds the {max_bytes}-byte render limit")]
    SourceTooLarge { max_bytes: usize },
    #[error("workflow Pack template is not UTF-8")]
    PackTemplateEncoding,
    #[error("Deliverable content is not UTF-8")]
    DeliverableContentEncoding,
    #[error("Deliverable must be approved and materialized before rendering")]
    DeliverableNotApproved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentTemplateDescriptor {
    pub bundle_id: &'static str,
    pub entrypoint: &'static str,
    pub resource: ResourceDescriptor,
}

const fn document_template_resource(kind: DocumentKind) -> ResourceId {
    match kind {
        DocumentKind::Cv => ResourceId::TemplateModernproCv,
        DocumentKind::CoverLetter
        | DocumentKind::ResearchStatement
        | DocumentKind::TeachingStatement => ResourceId::TemplateModernproCoverletter,
    }
}

const fn document_template_bundle(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Cv => "modernpro-cv",
        DocumentKind::CoverLetter
        | DocumentKind::ResearchStatement
        | DocumentKind::TeachingStatement => "modernpro-coverletter",
    }
}

#[must_use]
pub fn document_template_descriptor(kind: DocumentKind) -> DocumentTemplateDescriptor {
    DocumentTemplateDescriptor {
        bundle_id: document_template_bundle(kind),
        entrypoint: "canisend_render_document",
        resource: get(document_template_resource(kind)).descriptor,
    }
}

pub fn project_document_typst(
    source_artifact: &ArtifactReference,
    document: &DocumentRecord,
) -> Result<String, TypstProjectionError> {
    let unresolved = document
        .placeholders
        .iter()
        .filter(|placeholder| placeholder.resolution.is_none())
        .count();
    if unresolved > 0 {
        return Err(TypstProjectionError::UnresolvedTemplateFields { count: unresolved });
    }
    let template_descriptor = document_template_descriptor(document.kind);
    let template_resource = document_template_resource(document.kind);
    let template = std::str::from_utf8(get(template_resource).bytes)
        .map_err(|_| TypstProjectionError::TemplateEncoding)?;
    let mut output = String::with_capacity(template.len() + 2048);
    output.push_str(template);
    output.push_str(
        "\n\n// Managed CanISend Typst projection. Structured artifacts remain authoritative.\n",
    );
    writeln!(
        output,
        "// template: bundle:{} resource:{} version:{} sha256:{} entrypoint:{}",
        template_descriptor.bundle_id,
        template_descriptor.resource.id,
        template_descriptor.resource.version,
        template_descriptor.resource.sha256,
        template_descriptor.entrypoint,
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "// source-artifact: {}@{} sha256:{}",
        source_artifact.id,
        source_artifact.revision.get(),
        source_artifact.sha256
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "// document: {}@{} job:{}",
        document.id,
        document.revision.get(),
        document.job_id
    )
    .expect("writing to String cannot fail");
    output.push_str("#let canisend_document_data = (\n");
    writeln!(output, "  id: {},", typst_string(document.id.as_str()))
        .expect("writing to String cannot fail");
    writeln!(output, "  revision: {},", document.revision.get())
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "  kind: {},",
        typst_string(document_kind(document.kind))
    )
    .expect("writing to String cannot fail");
    writeln!(output, "  title: {},", typst_string(&document.title))
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "  generated-date: {},",
        typst_string(&document.generation.created_at.as_str()[..10])
    )
    .expect("writing to String cannot fail");
    output.push_str("  sections: (\n");
    for section in &document.sections {
        writeln!(
            output,
            "    // section: {}@{}",
            section.id,
            section.revision.get()
        )
        .expect("writing to String cannot fail");
        for claim in &section.claims {
            writeln!(
                output,
                "    // claim: {}@{} citations:{}",
                claim.id,
                claim.revision.get(),
                claim.citations.len()
            )
            .expect("writing to String cannot fail");
        }
        output.push_str("    (\n");
        writeln!(output, "      id: {},", typst_string(section.id.as_str()))
            .expect("writing to String cannot fail");
        match &section.heading {
            Some(heading) => writeln!(output, "      heading: {},", typst_string(heading)),
            None => writeln!(output, "      heading: none,"),
        }
        .expect("writing to String cannot fail");
        writeln!(output, "      body: {},", typst_string(section.body.trim()))
            .expect("writing to String cannot fail");
        output.push_str("    ),\n");
    }
    output.push_str("  ),\n  fields: (\n");
    for placeholder in &document.placeholders {
        let value = placeholder
            .resolution
            .as_deref()
            .expect("unresolved fields rejected above");
        writeln!(
            output,
            "    (key: {}, value: {}),",
            typst_string(&placeholder.key),
            typst_string(value)
        )
        .expect("writing to String cannot fail");
    }
    output.push_str("  ),\n)\n\n#canisend_render_document(canisend_document_data)\n");
    if output.len() > MAX_TYPST_SOURCE_BYTES {
        return Err(TypstProjectionError::SourceTooLarge {
            max_bytes: MAX_TYPST_SOURCE_BYTES,
        });
    }
    Ok(output)
}

/// Projects a Pack-owned, approved v3 Deliverable through its verified data-only Typst template.
pub fn project_deliverable_typst_v3(
    template: &[u8],
    pack: &ApplicationPackBindingV3,
    application_revision: Revision,
    deliverable: &DeliverableRecordV3,
    content: &[u8],
) -> Result<String, TypstProjectionError> {
    if deliverable.state != DeliverableStateV3::Approved || deliverable.content.is_none() {
        return Err(TypstProjectionError::DeliverableNotApproved);
    }
    let template =
        std::str::from_utf8(template).map_err(|_| TypstProjectionError::PackTemplateEncoding)?;
    let body = std::str::from_utf8(content)
        .map_err(|_| TypstProjectionError::DeliverableContentEncoding)?;
    let structured = if deliverable.media_type.as_deref()
        == Some(canisend_contracts::DELIVERABLE_DOCUMENT_MEDIA_TYPE_V3)
    {
        Some(
            canisend_contracts::DeliverableDocumentV3::decode(content)
                .map_err(|_| TypstProjectionError::DeliverableContentEncoding)?,
        )
    } else {
        None
    };
    let mut output = String::with_capacity(template.len() + body.len() + 1024);
    output.push_str(template);
    output.push_str(
        "\n\n// Managed CanISend v3 projection. The Pack-bound Application remains authoritative.\n",
    );
    writeln!(
        output,
        "// pack: {}@{} sha256:{}",
        pack.id, pack.version, pack.content_digest
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "// application-revision: {}",
        application_revision.get()
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "// deliverable: {}@{} kind:{} source-sha256:{}",
        deliverable.id,
        deliverable.revision.get(),
        deliverable.kind,
        deliverable
            .content
            .as_ref()
            .expect("approved Deliverable content checked above")
            .sha256
    )
    .expect("writing to String cannot fail");
    output.push_str("#let canisend_document_data = (\n");
    writeln!(output, "  id: {},", typst_string(deliverable.id.as_str()))
        .expect("writing to String cannot fail");
    writeln!(output, "  revision: {},", deliverable.revision.get())
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "  kind: {},",
        typst_string(deliverable.kind.local_id_str())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "  title: {},", typst_string(&deliverable.title))
        .expect("writing to String cannot fail");
    output.push_str("  generated-date: none,\n");
    output.push_str("  sections: (\n");
    if let Some(document) = &structured {
        for section in &document.sections {
            writeln!(
                output,
                "    (id: {}, heading: {}, body: {}),",
                typst_string(section.id.as_str()),
                section
                    .heading
                    .as_deref()
                    .map_or_else(|| "none".to_owned(), typst_string),
                typst_string(&section.body.text)
            )
            .expect("writing to String cannot fail");
        }
    } else {
        writeln!(
            output,
            "    (id: \"content\", heading: none, body: {}),",
            typst_string(body.trim())
        )
        .expect("writing to String cannot fail");
    }
    output.push_str("  ),\n  fields: (\n");
    if let Some(document) = &structured {
        for field in &document.fields {
            writeln!(
                output,
                "    (key: {}, value: {}),",
                typst_string(field.key.as_str()),
                typst_string(&field.value.text)
            )
            .expect("writing to String cannot fail");
        }
    }
    output.push_str("  ),\n)\n\n#canisend_render_document(canisend_document_data)\n");
    if output.len() > MAX_TYPST_SOURCE_BYTES {
        return Err(TypstProjectionError::SourceTooLarge {
            max_bytes: MAX_TYPST_SOURCE_BYTES,
        });
    }
    Ok(output)
}

fn typst_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            control if control.is_control() => {
                write!(output, "\\u{{{:X}}}", control as u32)
                    .expect("writing to String cannot fail");
            }
            other => output.push(other),
        }
    }
    output.push('"');
    output
}

const fn document_kind(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::CoverLetter => "cover-letter",
        DocumentKind::ResearchStatement => "research-statement",
        DocumentKind::TeachingStatement => "teaching-statement",
        DocumentKind::Cv => "cv",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedPdf {
    bytes: Vec<u8>,
    page_count: u32,
    warning_count: usize,
    elapsed: Duration,
}

impl RenderedPdf {
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    #[must_use]
    pub const fn page_count(&self) -> u32 {
        self.page_count
    }

    #[must_use]
    pub const fn warning_count(&self) -> usize {
        self.warning_count
    }

    #[must_use]
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }
}

pub use canisend_core::RenderError as EmbeddedRenderError;

#[derive(Debug, Default, Clone, Copy)]
pub struct EmbeddedTypstCompiler;

impl EmbeddedTypstCompiler {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    pub fn compile_pdf(&self, source: &str) -> Result<RenderedPdf, EmbeddedRenderError> {
        if source.len() > MAX_TYPST_SOURCE_BYTES {
            return Err(EmbeddedRenderError::SourceTooLarge {
                max_bytes: MAX_TYPST_SOURCE_BYTES,
            });
        }

        let started = Instant::now();
        let engine = TypstEngine::builder()
            .main_file(source)
            .fonts(EMBEDDED_FONTS.iter().cloned())
            .build();
        let compiled = engine.compile::<PagedDocument>();
        let warning_count = compiled.warnings.len();
        let document = compiled.output.map_err(safe_compile_error)?;
        enforce_time_budget(started.elapsed())?;
        ensure_glyph_coverage(&document)?;
        let bytes = typst_pdf::pdf(&document, &Default::default()).map_err(|diagnostics| {
            EmbeddedRenderError::PdfExportFailed {
                diagnostic_count: diagnostics.len(),
            }
        })?;
        let elapsed = started.elapsed();
        enforce_time_budget(elapsed)?;
        if bytes.len() > MAX_RENDER_PDF_BYTES {
            return Err(EmbeddedRenderError::PdfTooLarge {
                max_bytes: MAX_RENDER_PDF_BYTES,
            });
        }
        let page_count = validate_rendered_pdf(&bytes)?;
        Ok(RenderedPdf {
            bytes,
            page_count,
            warning_count,
            elapsed,
        })
    }
}

// Typst may emit .notdef (glyph 0) without a warning. Inspect the shaped
// glyphs after fallback, including nested frames, before producing PDF bytes.
fn ensure_glyph_coverage(document: &PagedDocument) -> Result<(), EmbeddedRenderError> {
    for (index, page) in document.pages().iter().enumerate() {
        if has_missing_glyph(&page.frame) {
            return Err(EmbeddedRenderError::MissingGlyph { page: index + 1 });
        }
    }
    Ok(())
}

fn has_missing_glyph(frame: &Frame) -> bool {
    frame.items().any(|(_, item)| match item {
        FrameItem::Group(group) => has_missing_glyph(&group.frame),
        FrameItem::Text(text) => text.glyphs.iter().any(|glyph| glyph.id == 0),
        _ => false,
    })
}

impl RenderExecutor for EmbeddedTypstCompiler {
    fn project_document(
        &mut self,
        source_artifact: &ArtifactReference,
        document: &DocumentRecord,
    ) -> Result<String, RenderError> {
        project_document_typst(source_artifact, document).map_err(render_projection_error)
    }

    fn render_pdf(&mut self, source: &str) -> Result<RenderedPdfOutput, RenderError> {
        let rendered = self.compile_pdf(source)?;
        Ok(RenderedPdfOutput {
            page_count: rendered.page_count(),
            warning_count: rendered.warning_count(),
            elapsed_millis: rendered.elapsed().as_millis(),
            pdf_bytes: rendered.into_bytes(),
        })
    }

    fn validate_pdf(&mut self, bytes: &[u8]) -> Result<u32, RenderError> {
        validate_rendered_pdf(bytes)
    }

    fn project_deliverable(
        &mut self,
        template: &[u8],
        pack: &ApplicationPackBindingV3,
        application_revision: Revision,
        deliverable: &DeliverableRecordV3,
        content: &[u8],
    ) -> Result<String, RenderError> {
        project_deliverable_typst_v3(template, pack, application_revision, deliverable, content)
            .map_err(render_projection_error)
    }
}

pub fn render_acceptance_probe() -> Result<RenderedPdf, EmbeddedRenderError> {
    EmbeddedTypstCompiler::new().compile_pdf(CROSS_PLATFORM_RENDER_PROBE)
}

pub fn validate_rendered_pdf(bytes: &[u8]) -> Result<u32, EmbeddedRenderError> {
    if bytes.len() > MAX_RENDER_PDF_BYTES || !bytes.starts_with(b"%PDF-") {
        return Err(EmbeddedRenderError::InvalidPdf);
    }
    let document = lopdf::Document::load_mem(bytes).map_err(|_| EmbeddedRenderError::InvalidPdf)?;
    if document.is_encrypted() {
        return Err(EmbeddedRenderError::EncryptedPdf);
    }
    let page_count = document.get_pages().len();
    if page_count == 0 || page_count > crate::pdf::MAX_PDF_PAGES {
        return Err(EmbeddedRenderError::PageCountInvalid);
    }
    u32::try_from(page_count).map_err(|_| EmbeddedRenderError::PageCountInvalid)
}

fn safe_compile_error(error: TypstAsLibError) -> EmbeddedRenderError {
    let (kind, diagnostic_count) = match error {
        TypstAsLibError::TypstSource(diagnostics) => ("source", diagnostics.len()),
        TypstAsLibError::TypstFile(_) => ("file", 1),
        TypstAsLibError::MainSourceFileDoesNotExist(_) => ("main-source", 1),
        TypstAsLibError::HintedString(_) => ("hinted", 1),
        TypstAsLibError::Unspecified(_) => ("unspecified", 1),
    };
    EmbeddedRenderError::CompileFailed {
        kind,
        diagnostic_count,
    }
}

fn enforce_time_budget(elapsed: Duration) -> Result<(), EmbeddedRenderError> {
    if elapsed.as_millis() > MAX_RENDER_MILLIS {
        Err(EmbeddedRenderError::TimeBudgetExceeded {
            max_millis: MAX_RENDER_MILLIS,
        })
    } else {
        Ok(())
    }
}

fn render_projection_error(error: TypstProjectionError) -> RenderError {
    match error {
        TypstProjectionError::TemplateEncoding => RenderError::DocumentTemplateEncoding,
        TypstProjectionError::UnresolvedTemplateFields { count } => {
            RenderError::UnresolvedTemplateFields { count }
        }
        TypstProjectionError::SourceTooLarge { max_bytes } => {
            RenderError::ProjectionSourceTooLarge { max_bytes }
        }
        TypstProjectionError::PackTemplateEncoding => RenderError::PackTemplateEncoding,
        TypstProjectionError::DeliverableContentEncoding => RenderError::DeliverableContentEncoding,
        TypstProjectionError::DeliverableNotApproved => RenderError::DeliverableNotApproved,
    }
}

#[cfg(test)]
mod tests {
    use canisend_contracts::{
        ActorKind, ArtifactKind, ArtifactReference, DocumentGenerationMetadata, DocumentKind,
        DocumentPlaceholderRecord, DocumentRecord, DocumentSectionKind, DocumentSectionRecord,
        EntityId, ExecutionMode, Revision, Sha256Digest, UtcTimestamp,
    };
    use canisend_core::{RenderError, RenderExecutor};
    use canisend_resources::{ResourceId, get};

    use super::{
        EmbeddedRenderError, EmbeddedTypstCompiler, MAX_RENDER_PDF_BYTES, MAX_TYPST_SOURCE_BYTES,
        TypstProjectionError, document_template_descriptor, project_document_typst,
        render_acceptance_probe, validate_rendered_pdf,
    };

    #[test]
    fn embedded_template_and_fonts_render_without_external_files() {
        let template = std::str::from_utf8(get(ResourceId::TemplateModernproCoverletter).bytes)
            .expect("embedded Typst template is UTF-8");
        let source = format!(
            r#"{template}
#canisend_render_document((
  title: "Application for Example Role",
  kind: "cover-letter",
  generated-date: "2026-08-01",
  sections: ((heading: none, body: "Evidence-backed application."),),
  fields: (
    (key: "candidate-name", value: "Ada Lovelace"),
    (key: "recipient-institution", value: "University X"),
  ),
))"#
        );
        let rendered = EmbeddedTypstCompiler::new()
            .compile_pdf(&source)
            .expect("embedded renderer");

        assert!(rendered.bytes().starts_with(b"%PDF-"));
        assert!(rendered.bytes().len() < MAX_RENDER_PDF_BYTES);
        assert_eq!(rendered.page_count(), 1);
        assert_eq!(rendered.warning_count(), 0);
        assert!(!rendered.elapsed().is_zero());
        let text = pdf_extract::extract_text_from_mem(rendered.bytes()).expect("extract PDF text");
        assert!(text.contains("Ada Lovelace"));
        assert!(text.contains("Evidence-backed application"));
    }

    #[test]
    fn core_render_executor_projects_compiles_and_validates() {
        let source_artifact = artifact_reference(ArtifactKind::CoverLetter, 10);
        let mut executor = EmbeddedTypstCompiler::new();
        let output = executor
            .render_document(&source_artifact, &document(DocumentKind::CoverLetter, true))
            .expect("Core render executor");
        assert_eq!(
            executor
                .validate_pdf(&output.pdf_bytes)
                .expect("validate port output"),
            output.page_count
        );
        assert!(output.typst_source.contains("canisend_render_document"));
        assert_eq!(
            executor.project_document(
                &source_artifact,
                &document(DocumentKind::CoverLetter, false)
            ),
            Err(RenderError::UnresolvedTemplateFields { count: 1 })
        );
    }

    #[test]
    fn rendered_pdf_validation_rejects_malformed_inputs() {
        assert_eq!(
            validate_rendered_pdf(b"%PDF-not-a-document"),
            Err(EmbeddedRenderError::InvalidPdf)
        );
        assert_eq!(
            validate_rendered_pdf(b"not-a-pdf"),
            Err(EmbeddedRenderError::InvalidPdf)
        );
    }

    #[test]
    fn cross_platform_probe_covers_unicode_math_urls_lists_and_page_breaks() {
        let rendered = render_acceptance_probe().expect("cross-platform render probe");
        assert_eq!(rendered.page_count(), 2);
        assert_eq!(rendered.warning_count(), 0);
        let text = pdf_extract::extract_text_from_mem(rendered.bytes()).expect("probe PDF text");
        assert!(text.contains("CanISend cross-platform acceptance"));
        assert!(text.contains("résumé"));
        assert!(text.contains("Ελληνικά"));
        assert!(text.contains("Кириллица"));
        assert!(text.contains("中文简历"));
        assert!(text.contains("example.edu/jobs"));
        assert!(text.contains("Explicit second page"));
    }

    #[test]
    fn missing_user_font_is_a_bounded_warning_with_embedded_fallback() {
        let rendered = EmbeddedTypstCompiler::new()
            .compile_pdf(
                r#"#set text(font: ("CanISend Missing User Font", "Libertinus Serif"))
Missing user font behavior remains deterministic."#,
            )
            .expect("embedded fallback renders without system-font access");
        assert!(rendered.warning_count() > 0);
        assert_eq!(rendered.page_count(), 1);
        let text = pdf_extract::extract_text_from_mem(rendered.bytes()).expect("fallback PDF text");
        assert!(text.contains("Missing user font behavior"));
    }

    #[test]
    fn missing_glyphs_block_pdf_export_without_echoing_private_text() {
        let mut compiler = EmbeddedTypstCompiler::new();
        let source = "First page.\n#pagebreak()\n#rotate(5deg)[Private sentinel \u{10348}]";
        let error = compiler.render_pdf(source).expect_err("missing glyph");
        assert_eq!(error, RenderError::MissingGlyph { page: 2 });
        let message = error.to_string();
        assert!(message.contains("page 2"));
        assert!(!message.contains("Private sentinel"));
        assert!(!message.contains('\u{10348}'));

        compiler
            .render_pdf("#let unused = [\u{10348}]\nOnly this text is rendered.")
            .expect("unsupported characters outside rendered content are harmless");
    }

    #[test]
    fn missing_chinese_glyphs_are_detected_with_only_the_base_fonts() {
        let engine = typst_as_lib::TypstEngine::builder()
            .main_file("中文")
            .fonts(typst_assets::fonts())
            .build();
        let document = engine.compile().output.expect("layout completes");
        assert_eq!(
            super::ensure_glyph_coverage(&document),
            Err(RenderError::MissingGlyph { page: 1 })
        );
    }

    #[test]
    fn source_and_file_world_are_fail_closed_and_diagnostics_are_body_free() {
        let oversized = "x".repeat(MAX_TYPST_SOURCE_BYTES + 1);
        assert_eq!(
            EmbeddedTypstCompiler::new().compile_pdf(&oversized),
            Err(EmbeddedRenderError::SourceTooLarge {
                max_bytes: MAX_TYPST_SOURCE_BYTES
            })
        );

        let private_path = "/private/canisend-render-sentinel";
        let error = EmbeddedTypstCompiler::new()
            .compile_pdf(&format!("#read(\"{private_path}\")"))
            .expect_err("restricted world rejects filesystem reads");
        assert!(matches!(error, EmbeddedRenderError::CompileFailed { .. }));
        assert!(!error.to_string().contains(private_path));

        let package = "@preview/canisend-network-sentinel:0.1.0";
        let error = EmbeddedTypstCompiler::new()
            .compile_pdf(&format!("#import \"{package}\": *"))
            .expect_err("restricted world has no package resolver");
        assert!(!error.to_string().contains(package));
    }

    #[test]
    fn every_document_kind_projects_escaped_self_contained_typst() {
        let source_artifact = artifact_reference(ArtifactKind::CoverLetter, 10);
        for kind in DocumentKind::ALL {
            let document = document(kind, true);
            let source = project_document_typst(&source_artifact, &document)
                .expect("self-contained Typst projection");
            assert!(source.contains("Structured artifacts remain authoritative"));
            assert!(source.contains("\\\"/private/canisend-injection-sentinel\\\""));
            let rendered = EmbeddedTypstCompiler::new()
                .compile_pdf(&source)
                .expect("escaped projection compiles");
            assert_eq!(rendered.warning_count(), 0);
            let text = pdf_extract::extract_text_from_mem(rendered.bytes())
                .expect("extract projected PDF text");
            assert!(
                text.to_ascii_lowercase()
                    .contains("canisend injection sentinel")
            );
            assert!(text.contains("#read"));
        }
    }

    #[test]
    fn document_kinds_select_the_pinned_modernpro_bundle_entrypoints() {
        for kind in DocumentKind::ALL {
            let descriptor = document_template_descriptor(kind);
            assert_eq!(descriptor.entrypoint, "canisend_render_document");
            let (expected_bundle, expected_resource) = match kind {
                DocumentKind::Cv => ("modernpro-cv", "template.modernpro-cv"),
                DocumentKind::CoverLetter
                | DocumentKind::ResearchStatement
                | DocumentKind::TeachingStatement => {
                    ("modernpro-coverletter", "template.modernpro-coverletter")
                }
            };
            assert_eq!(descriptor.bundle_id, expected_bundle);
            assert_eq!(descriptor.resource.id, expected_resource);

            let source = project_document_typst(
                &artifact_reference(ArtifactKind::CoverLetter, 10),
                &document(kind, true),
            )
            .expect("template-routed projection");
            assert!(source.contains(&format!("resource:{expected_resource}")));
            assert!(source.contains(&format!(
                "version:{} sha256:{}",
                descriptor.resource.version, descriptor.resource.sha256
            )));
            assert!(source.contains("generated-date: \"2026-07-18\""));
            assert!(!source.contains("#import \"@preview/"));
        }
    }

    #[test]
    fn active_statement_template_renders_every_section_kind_without_warnings() {
        const SECTION_KINDS: [DocumentSectionKind; 11] = [
            DocumentSectionKind::Opening,
            DocumentSectionKind::Fit,
            DocumentSectionKind::Research,
            DocumentSectionKind::Teaching,
            DocumentSectionKind::Service,
            DocumentSectionKind::Experience,
            DocumentSectionKind::Education,
            DocumentSectionKind::Publications,
            DocumentSectionKind::Skills,
            DocumentSectionKind::Closing,
            DocumentSectionKind::Other,
        ];

        let mut document = document(DocumentKind::ResearchStatement, true);
        document.title = "Latest template contract — résumé".to_owned();
        document.sections = SECTION_KINDS
            .into_iter()
            .enumerate()
            .map(|(index, kind)| DocumentSectionRecord {
                id: entity(100 + index as u64),
                kind,
                heading: Some(format!("Section {}", index + 1)),
                body: format!(
                    "Evidence {} covers résumé, Ελληνικά, Кириллица, symbols § ±, and https://example.edu/jobs/{}.",
                    index + 1,
                    index + 1
                ),
                claims: Vec::new(),
                revision: Revision::try_new(1).expect("revision"),
            })
            .collect();
        let source = project_document_typst(
            &artifact_reference(ArtifactKind::ResearchStatement, 20),
            &document,
        )
        .expect("latest application template projection");
        let rendered = EmbeddedTypstCompiler::new()
            .compile_pdf(&source)
            .expect("latest application template render");

        assert_eq!(rendered.warning_count(), 0);
        assert!(rendered.page_count() >= 1);
        let text = pdf_extract::extract_text_from_mem(rendered.bytes())
            .expect("extract latest-template contract text");
        assert!(text.contains("Latest template contract"));
        assert!(text.contains("résumé"));
        assert!(text.contains("Ελληνικά"));
        assert!(text.contains("Кириллица"));
        assert!(text.contains("https://example.edu/jobs/11"));
    }

    #[test]
    fn modernpro_headers_preserve_long_profile_contacts_in_every_document_kind() {
        let fields = [
            ("candidate-name", "Dr. Nova Placeholder"),
            (
                "candidate-role",
                "Researcher in Synthetic Application Systems",
            ),
            ("candidate-address", "Sample City, Exampleland"),
            (
                "email",
                "nova.placeholder.with.a.long.contact.label@candidate.invalid",
            ),
            ("phone", "+00 000 000 000"),
            (
                "website",
                "https://candidate.invalid/research/synthetic-application-systems/selected-publications",
            ),
            (
                "linkedin",
                "https://network.invalid/in/nova-placeholder-synthetic-researcher",
            ),
            ("location", "Sample City, Exampleland"),
        ];
        for kind in DocumentKind::ALL {
            let mut document = document(kind, true);
            document.sections[0].body =
                "Synthetic profile body remains below the header.".to_owned();
            document.placeholders = fields
                .iter()
                .enumerate()
                .map(|(index, (key, value))| DocumentPlaceholderRecord {
                    id: entity(100 + index as u64),
                    key: (*key).to_owned(),
                    instruction: "Use the reviewed synthetic profile field".to_owned(),
                    required: true,
                    resolution: Some((*value).to_owned()),
                    revision: Revision::try_new(1).expect("revision"),
                })
                .collect();
            let source = project_document_typst(
                &artifact_reference(ArtifactKind::CoverLetter, 40),
                &document,
            )
            .expect("long-profile projection");
            let rendered = EmbeddedTypstCompiler::new()
                .compile_pdf(&source)
                .expect("long-profile render");
            assert_eq!(rendered.warning_count(), 0, "warnings for {kind:?}");
            assert_eq!(rendered.page_count(), 1, "unexpected overflow for {kind:?}");
            let text = pdf_extract::extract_text_from_mem(rendered.bytes())
                .expect("extract long-profile PDF text");
            let compact: String = text
                .chars()
                .filter(|character| !character.is_whitespace())
                .collect();
            for (_, value) in fields {
                let expected: String = value
                    .chars()
                    .filter(|character| !character.is_whitespace())
                    .collect();
                assert!(
                    compact.contains(&expected),
                    "missing profile field for {kind:?}: {value}"
                );
            }
            assert!(text.contains("Synthetic profile body remains below the header."));
        }
    }

    #[test]
    fn modernpro_projection_is_byte_stable_for_identical_structured_input() {
        let source_artifact = artifact_reference(ArtifactKind::CoverLetter, 40);
        for kind in DocumentKind::ALL {
            let source = project_document_typst(&source_artifact, &document(kind, true))
                .expect("deterministic ModernPro projection");
            let first = EmbeddedTypstCompiler::new()
                .compile_pdf(&source)
                .expect("first deterministic render");
            let second = EmbeddedTypstCompiler::new()
                .compile_pdf(&source)
                .expect("second deterministic render");
            assert_eq!(first.bytes(), second.bytes(), "render drift for {kind:?}");
        }
    }

    #[test]
    fn unresolved_template_fields_fail_before_source_generation() {
        let error = project_document_typst(
            &artifact_reference(ArtifactKind::CoverLetter, 10),
            &document(DocumentKind::CoverLetter, false),
        )
        .expect_err("unresolved field");
        assert_eq!(
            error,
            TypstProjectionError::UnresolvedTemplateFields { count: 1 }
        );
    }

    fn document(kind: DocumentKind, resolved: bool) -> DocumentRecord {
        DocumentRecord {
            id: entity(1),
            job_id: entity(2),
            plan_artifact: artifact_reference(ArtifactKind::ApplicationPlan, 3),
            planned_document: canisend_contracts::PlannedDocumentRevisionReference {
                id: entity(4),
                revision: Revision::try_new(1).expect("revision"),
            },
            kind,
            title: "CanISend injection sentinel".to_owned(),
            sections: vec![DocumentSectionRecord {
                id: entity(5),
                kind: DocumentSectionKind::Other,
                heading: Some("Quoted heading".to_owned()),
                body: "Literal #read(\"/private/canisend-injection-sentinel\") \\\\ [safe] résumé"
                    .to_owned(),
                claims: Vec::new(),
                revision: Revision::try_new(1).expect("revision"),
            }],
            placeholders: vec![DocumentPlaceholderRecord {
                id: entity(6),
                key: "addressee".to_owned(),
                instruction: "Confirm the addressee".to_owned(),
                required: true,
                resolution: resolved.then(|| "Selection Committee".to_owned()),
                revision: Revision::try_new(1).expect("revision"),
            }],
            generation: DocumentGenerationMetadata {
                actor: ActorKind::HostAgent,
                execution_mode: ExecutionMode::HostAgent,
                task_id: entity(7),
                prompt_resource_id: "prompt.document-draft".to_owned(),
                created_at: UtcTimestamp::try_new("2026-07-18T04:00:00Z").expect("timestamp"),
            },
            revision: Revision::try_new(1).expect("revision"),
        }
    }

    fn artifact_reference(kind: ArtifactKind, suffix: u64) -> ArtifactReference {
        ArtifactReference {
            kind,
            id: entity(suffix),
            revision: Revision::try_new(1).expect("revision"),
            sha256: Sha256Digest::try_new(format!("{suffix:064x}")).expect("digest"),
        }
    }

    fn entity(suffix: u64) -> EntityId {
        EntityId::try_new(format!("019f2f55-7c00-7000-8000-{suffix:012x}")).expect("entity ID")
    }
}
