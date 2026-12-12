use canisend_io::EmbeddedTypstCompiler;
use canisend_resources::{ResourceId, get};

#[test]
fn materials_skill_keeps_nested_cv_items_in_order_across_pages() {
    let guide = std::str::from_utf8(get(ResourceId::SkillCanisendMaterialsTypst).bytes).unwrap();
    let mut examples = guide
        .split("```typst\n")
        .skip(1)
        .map(|block| block.split_once("\n```").expect("closed Typst example").0);
    let profile = examples.next().expect("profile definition");
    let cv = examples.next().expect("standalone CV example");

    // Inline the pinned upstream package only. Standalone authors do not use the managed adapter.
    let template = get(ResourceId::TemplateModernproCv);
    let (package, _) = std::str::from_utf8(template.bytes)
        .unwrap()
        .split_once("// CanISend offline adapter.")
        .expect("upstream CV source");
    let (import, cv) = cv.split_once('\n').unwrap();
    assert!(import.contains(&format!(
        "@preview/modernpro-cv:{}",
        template.descriptor.version
    )));

    let (entry, details) = cv.split_once("details: [").expect("CV entry details");
    let (_, tail) = details.split_once("],").expect("end of details");
    let expected: Vec<_> = (1..=20).map(|i| format!("MARK{i:02}")).collect();
    let items = expected
        .iter()
        .map(|mark| format!("      - #lorem(40) {mark}"))
        .collect::<Vec<_>>()
        .join("\n");
    let source = format!(
        "{package}\n{profile}\n{entry}details: [\n    - Selected publications\n{items}\n  ],{tail}"
    );
    let pdf = EmbeddedTypstCompiler::new().compile_pdf(&source).unwrap();
    let pages = pdf_extract::extract_text_from_mem_by_pages(pdf.bytes()).unwrap();
    assert!(pages.iter().filter(|p| p.contains("MARK")).count() > 1);
    let actual: Vec<_> = pages
        .iter()
        .flat_map(|page| page.split_whitespace())
        .filter(|word| word.starts_with("MARK"))
        .collect();
    assert_eq!(actual, expected);
}
