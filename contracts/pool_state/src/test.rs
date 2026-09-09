#![cfg(test)]
use super::*;
use soroban_sdk::{Env, Symbol, String, Vec};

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

#[test]
fn test_batch_get_pool_reserves() {
    let env = Env::default();
    let contract_id = env.register_contract(None, PoolStateContract);
    let client = PoolStateContractClient::new(&env, &contract_id);

    let pool1 = Symbol::new(&env, "pool1");
    let pool2 = Symbol::new(&env, "pool2");

    client.set_reserves(&pool1, &1000, &2000);
    client.set_reserves(&pool2, &3000, &4000);

    let mut query = Vec::new(&env);
    query.push_back(pool1.clone());
    query.push_back(pool2.clone());

    let results = client.batch_get_pool_reserves(&query);
    assert_eq!(results.len(), 2);

    let res1 = results.get(0).unwrap();
    assert_eq!(res1.pool_id, pool1);
    assert_eq!(res1.reserve0, 1000);
    assert_eq!(res1.reserve1, 2000);

    let res2 = results.get(1).unwrap();
    assert_eq!(res2.pool_id, pool2);
    assert_eq!(res2.reserve0, 3000);
    assert_eq!(res2.reserve1, 4000);
}

