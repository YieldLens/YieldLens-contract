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

#[test]
fn test_circular_buffer_pruning() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ApyAggregatorContract);
    let client = ApyAggregatorContractClient::new(&env, &contract_id);

    let protocol = Symbol::new(&env, "Phoenix");
    // Store 35 snapshots - max limit is 30
    for i in 1..=35 {
        client.store_apy_snapshot(&protocol, &(i as u64 * 100), &(1500 + i as u32 * 10));
    }

    let count = client.get_protocol_count(&protocol);
    assert_eq!(count, 30);

    let history = client.get_historical_apy(&protocol, &50);
    assert_eq!(history.len(), 30);
}

#[test]
fn test_dynamic_fee_calculations() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ApyAggregatorContract);
    let client = ApyAggregatorContractClient::new(&env, &contract_id);

    // 10% gross APY (1000 bps), 20% protocol cut (2000 bps) -> 8% net APY (800 bps)
    let net = client.calculate_net_apy(&1000, &2000);
    assert_eq!(net, 800);

    // 100% protocol cut -> 0% net
    assert_eq!(client.calculate_net_apy(&1500, &10000), 0);

    // 0% protocol cut -> 1500 bps
    assert_eq!(client.calculate_net_apy(&1500, &0), 1500);

    // Fee adjusted APY:
    // TVL = $1,000,000, 24h Volume = $100,000, fee tier = 30 bps (0.3%), protocol cut = 16.6% (1666 bps)
    let fee_apy = client.calculate_fee_adjusted_apy(
        &100_000,    // 24h volume
        &1_000_000,   // TVL
        &30,          // 0.3% pool fee tier
        &1666,        // ~1/6 protocol cut
    );
    assert!(fee_apy > 0);

    // Zero TVL edge case returns 0 without division by zero panic
    let zero_tvl = client.calculate_fee_adjusted_apy(&500_000, &0, &30, &1666);
    assert_eq!(zero_tvl, 0);
}

