use alloy_primitives::{address, bytes, U256};
use revm::{
    db::{CacheDB, EmptyDB},
    primitives::{AccountInfo, Bytecode, TransactTo, TxEnv},
    Evm,
};
use smartmuv_evm::sniffer::StorageSniffer;

#[test]
fn test_sniffer_sload_sstore() {
    let mut db = CacheDB::new(EmptyDB::default());
    let contract_addr = address!("0d2026b3EE6eC71FC6746ADb6311F6d3Ba1C000B");

    // Simple contract: sstore(0, 1); sload(0);
    // PUSH1 1 PUSH1 0 SSTORE PUSH1 0 SLOAD
    // 6001600055600054
    let bytecode = bytes!("6001600055600054");

    db.insert_account_info(
        contract_addr,
        AccountInfo {
            code: Some(Bytecode::new_raw(bytecode)),
            ..Default::default()
        },
    );

    let mut evm = Evm::builder()
        .with_db(db)
        .with_external_context(StorageSniffer::new())
        .append_handler_register(revm::inspector_handle_register)
        .build();

    let tx = TxEnv {
        caller: address!("0000000000000000000000000000000000000001"),
        transact_to: TransactTo::Call(contract_addr),
        gas_limit: 1_000_000,
        ..Default::default()
    };

    *evm.tx_mut() = tx;

    let result = evm.transact();
    assert!(result.is_ok());

    let sniffer = evm.context.external;
    let profile = sniffer
        .profiles
        .get(&contract_addr)
        .expect("Profile not found");

    // Check slot 0
    let slot0 = profile
        .slots
        .get(&U256::ZERO)
        .expect("Slot 0 trace not found");
    assert_eq!(slot0.write_count, 1);
    assert_eq!(slot0.read_count, 1);
    assert_eq!(slot0.final_value, U256::from(1));
}
