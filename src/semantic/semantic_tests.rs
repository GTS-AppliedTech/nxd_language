use super::*;

#[test]
fn arithmetic_result_types_follow_nxd_rules() {
    for op in ["ADD", "SUB", "MUL"] {
        assert_eq!(arithmetic_result_type(op, "int", "int").unwrap(), "int");
        assert_eq!(arithmetic_result_type(op, "int", "float").unwrap(), "float");
        assert_eq!(arithmetic_result_type(op, "float", "int").unwrap(), "float");
        assert_eq!(
            arithmetic_result_type(op, "float", "float").unwrap(),
            "float"
        );
    }

    for op in ["DIV", "MOD"] {
        for left in ["int", "float"] {
            for right in ["int", "float"] {
                assert_eq!(arithmetic_result_type(op, left, right).unwrap(), "float");
            }
        }
    }
}

#[test]
fn arithmetic_rejects_non_numeric_operands() {
    assert!(arithmetic_result_type("ADD", "int", "string").is_err());
    assert!(arithmetic_result_type("MUL", "bool", "float").is_err());
}
