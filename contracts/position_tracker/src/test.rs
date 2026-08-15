#![cfg(test)]
use super::*;
use soroban_sdk::{Env, Symbol, String, Address, testutils::Address as _};

#[test]
fn test_register_and_get_position() {
    let env = Env::default();
        env.mock_all_auths();
    let contract_id = env.register_contract(None, PositionTrackerContract);
    let client = PositionTrackerContractClient::new(&env, &contract_id);

    let owner = Address::generate(&env);
    let pool_id = Symbol::new(&env, "xlm_usdc");
    let protocol = Symbol::new(&env, "Soroswap");

    client.register_position(&owner, &pool_id, &protocol, &10000);
    let position = client.get_position(&owner, &pool_id).unwrap();
    assert_eq!(position.liquidity, 10000);
    assert_eq!(position.active, true);
}

#[test]
#[should_panic(expected = "position already exists")]
fn test_register_duplicate_panics() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, PositionTrackerContract);
    let client = PositionTrackerContractClient::new(&env, &contract_id);

    let owner = Address::generate(&env);
    let pool_id = Symbol::new(&env, "pool1");

    client.register_position(&owner, &pool_id, &Symbol::new(&env, "test"), &5000);

    // Second registration should panic
    client.register_position(&owner, &pool_id, &Symbol::new(&env, "test"), &3000);
}

#[test]
fn test_update_position() {
    let env = Env::default();
        env.mock_all_auths();
    let contract_id = env.register_contract(None, PositionTrackerContract);
    let client = PositionTrackerContractClient::new(&env, &contract_id);

    let owner = Address::generate(&env);
    let pool_id = Symbol::new(&env, "xlm_usdc");

    client.register_position(&owner, &pool_id, &Symbol::new(&env, "Aquarius"), &12000);
    client.update_position(&owner, &pool_id, &13500);
    let position = client.get_position(&owner, &pool_id).unwrap();
    assert_eq!(position.current_value, 13500);
}

#[test]
fn test_close_position() {
    let env = Env::default();
        env.mock_all_auths();
    let contract_id = env.register_contract(None, PositionTrackerContract);
    let client = PositionTrackerContractClient::new(&env, &contract_id);

    let owner = Address::generate(&env);
    let pool_id = Symbol::new(&env, "pool1");

    client.register_position(&owner, &pool_id, &Symbol::new(&env, "test"), &8000);
    client.close_position(&owner, &pool_id);
    let position = client.get_position(&owner, &pool_id).unwrap();
    assert_eq!(position.active, false);
}
