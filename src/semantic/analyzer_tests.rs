use super::*;

#[test]
fn registers_enum_and_union_variants() {
    let mut analyzer = Analyzer::new(TraitRegistry::new());

    let types = vec![
        IRTypeDecl::Enum(IREnum {
            name: "COLOR".to_string(),
            variants: vec!["RED".to_string(), "GREEN".to_string(), "BLUE".to_string()],
        }),
        IRTypeDecl::Union(IRUnion {
            name: "RESULT".to_string(),
            variants: vec![
                IRUnionVariant {
                    kind: "OK".to_string(),
                    fields: vec![],
                },
                IRUnionVariant {
                    kind: "ERR".to_string(),
                    fields: vec![],
                },
            ],
        }),
    ];

    analyzer
        .analyze_types(&types)
        .expect("Type registration should succeed");

    match analyzer.symbols.resolve("COLOR") {
        Some(Symbol::Type { kind, variants, .. }) => {
            assert!(matches!(kind, TypeKind::Enum));
            assert_eq!(variants, &vec!["RED", "GREEN", "BLUE"]);
        }
        _ => panic!("Expected COLOR enum symbol"),
    }

    match analyzer.symbols.resolve("RESULT") {
        Some(Symbol::Type { kind, variants, .. }) => {
            assert!(matches!(kind, TypeKind::Union));
            assert_eq!(variants, &vec!["OK", "ERR"]);
        }
        _ => panic!("Expected RESULT union symbol"),
    }
}
