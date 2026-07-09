#![cfg(test)]
use super::*;
use soroban_sdk::{Env, Symbol};

#[test]
fn test_store_and_get_apy_snapshot() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ApyAggregatorContract);
    let client = ApyAggregatorContractClient::new(&env, &contract_id);

    let protocol = Symbol::new(&env, "Soroswap");
    client.store_apy_snapshot(&protocol, &1000, &1850);
    client.store_apy_snapshot(&protocol, &2000, &1920);
    client.store_apy_snapshot(&protocol, &3000, &1880);

    let count = client.get_protocol_count(&protocol);
    assert_eq!(count, 3);
}

#[test]
fn test_calculate_average_apy() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ApyAggregatorContract);
    let client = ApyAggregatorContractClient::new(&env, &contract_id);

    let protocol = Symbol::new(&env, "Aquarius");
    client.store_apy_snapshot(&protocol, &1000, &2400);
    client.store_apy_snapshot(&protocol, &2000, &2600);
    client.store_apy_snapshot(&protocol, &3000, &2800);

    let average = client.calculate_average_apy(&protocol).unwrap();
    assert_eq!(average, 2600);
}

#[test]
fn test_empty_average_returns_none() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ApyAggregatorContract);
    let client = ApyAggregatorContractClient::new(&env, &contract_id);

    let protocol = Symbol::new(&env, "Empty");
    let avg = client.calculate_average_apy(&protocol);
    assert!(avg.is_none());
}
