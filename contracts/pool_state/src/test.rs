#![cfg(test)]
use super::*;
use soroban_sdk::{Env, Symbol, String};

#[test]
fn test_set_and_get_pool_info() {
    let env = Env::default();
    let contract_id = env.register_contract(None, PoolStateContract);
    let client = PoolStateContractClient::new(&env, &contract_id);

    let pool_id = Symbol::new(&env, "xlm_usdc");
    let info = PoolInfo {
        name: String::from_str(&env, "XLM/USDC Pool"),
        token_a: String::from_str(&env, "XLM"),
        token_b: String::from_str(&env, "USDC"),
        protocol: String::from_str(&env, "Soroswap"),
        fee_bps: 30,
    };

    client.set_pool_info(&pool_id, &info);
    let retrieved = client.get_pool_info(&pool_id).unwrap();
    assert_eq!(retrieved.name, info.name);
    assert_eq!(retrieved.fee_bps, 30);
}

#[test]
fn test_set_and_get_balance() {
    let env = Env::default();
    let contract_id = env.register_contract(None, PoolStateContract);
    let client = PoolStateContractClient::new(&env, &contract_id);

    let pool_id = Symbol::new(&env, "pool1");
    client.set_pool_balance(&pool_id, &1000000);
    let balance = client.get_pool_balance(&pool_id);
    assert_eq!(balance, 1000000);
}

#[test]
fn test_set_and_get_reserves() {
    let env = Env::default();
    let contract_id = env.register_contract(None, PoolStateContract);
    let client = PoolStateContractClient::new(&env, &contract_id);

    let pool_id = Symbol::new(&env, "pool1");
    client.set_reserves(&pool_id, &5000, &10000);
    let (reserve0, reserve1) = client.get_reserves(&pool_id);
    assert_eq!(reserve0, 5000);
    assert_eq!(reserve1, 10000);
}
