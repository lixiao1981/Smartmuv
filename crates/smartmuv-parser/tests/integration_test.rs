use smartmuv_core::types::{ElementaryType, PrimitiveKind, Type};
use smartmuv_parser::utils::NoOpImportResolver;
use smartmuv_parser::{ParserConfig, SourceParser};

#[test]
fn test_real_world_erc20() {
    // A simplified ERC20-like contract with inheritance and mappings
    // We place MyToken first so the parser (which currently returns the first contract) picks it up.
    let source = r#"
        contract MyToken is Ownable {
            string public name;
            string public symbol;
            uint8 public decimals;
            uint256 public totalSupply;
            
            mapping(address => uint256) public balanceOf;
            mapping(address => mapping(address => uint256)) public allowance;
        }

        contract Ownable {
            address public owner;
        }
    "#;

    let config = ParserConfig {
        recursion_limit: 64,
        import_resolver: Box::new(NoOpImportResolver),
    };

    let mut parser = SourceParser::new(config);
    let source_unit = parser.parse_str(source).expect("Parsing failed");
    let ir = &source_unit.contracts[0];

    println!("Parsed Contract IR: {:#?}", ir);

    // 1. Verify Contract Name
    assert_eq!(ir.name, "MyToken");

    // 2. Verify Inheritance
    // Should inherit from "Ownable"
    assert_eq!(ir.inheritance.base_contracts, vec!["Ownable"]);

    // 3. Verify State Variables
    // We expect: name, symbol, decimals, totalSupply, balanceOf, allowance (6 variables)
    assert_eq!(ir.state_variables.len(), 6);

    // Check 'name' (String)
    let name_var = &ir.state_variables[0];
    assert_eq!(name_var.name, "name");
    assert!(matches!(name_var.ty, Type::DynamicString));

    // Check 'decimals' (uint8)
    let decimals_var = &ir.state_variables[2];
    assert_eq!(decimals_var.name, "decimals");
    if let Type::Elementary(ElementaryType {
        kind: PrimitiveKind::Uint,
        byte_size: 1,
    }) = decimals_var.ty
    {
        // OK
    } else {
        panic!("Expected uint8 for decimals, got {:?}", decimals_var.ty);
    }

    // Check 'balanceOf' (mapping(address => uint256))
    let balance_var = &ir.state_variables[4];
    assert_eq!(balance_var.name, "balanceOf");
    if let Type::Mapping(m) = &balance_var.ty {
        // Key: Address
        if let Type::Elementary(e) = &m.key {
            assert_eq!(e.kind, PrimitiveKind::Address);
        } else {
            panic!("Expected address key");
        }

        // Value: Uint256
        if let Type::Elementary(e) = &m.value {
            assert_eq!(e.kind, PrimitiveKind::Uint);
            assert_eq!(e.byte_size, 32); // 256 bits = 32 bytes
        } else {
            panic!("Expected uint256 value");
        }
    } else {
        panic!("Expected mapping for balanceOf");
    }

    // Check 'allowance' (mapping(address => mapping(address => uint256)))
    let allowance_var = &ir.state_variables[5];
    assert_eq!(allowance_var.name, "allowance");
    if let Type::Mapping(outer) = &allowance_var.ty {
        // Outer Key: Address
        if let Type::Elementary(e) = &outer.key {
            assert_eq!(e.kind, PrimitiveKind::Address);
        }

        // Outer Value: Mapping(address => uint256)
        if let Type::Mapping(inner) = &outer.value {
            // Inner Key: Address
            if let Type::Elementary(e) = &inner.key {
                assert_eq!(e.kind, PrimitiveKind::Address);
            }
            // Inner Value: Uint256
            if let Type::Elementary(e) = &inner.value {
                assert_eq!(e.kind, PrimitiveKind::Uint);
                assert_eq!(e.byte_size, 32);
            }
        } else {
            panic!("Expected inner mapping");
        }
    } else {
        panic!("Expected outer mapping");
    }
}
