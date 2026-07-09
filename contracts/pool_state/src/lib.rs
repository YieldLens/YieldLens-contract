#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, String, Vec, IntoVal, Val};

#[contracttype]
pub struct PoolInfo {
    pub name: String,
    pub token_a: String,
    pub token_b: String,
    pub protocol: String,
    pub fee_bps: u32,
}

#[contract]
pub struct PoolStateContract;

#[contractimpl]
impl PoolStateContract {
    pub fn get_pool_info(env: Env, pool_id: Symbol) -> Option<PoolInfo> {
        env.storage().instance().get(&pool_id)
    }

    pub fn set_pool_info(env: Env, pool_id: Symbol, info: PoolInfo) {
        env.storage().instance().set(&pool_id, &info);
    }

    pub fn get_pool_balance(env: Env, pool_id: Symbol) -> i128 {
        env.storage().instance().get(&pool_id).unwrap_or(0)
    }

    pub fn set_pool_balance(env: Env, pool_id: Symbol, balance: i128) {
        env.storage().instance().set(&pool_id, &balance);
    }

    pub fn get_reserves(env: Env, pool_id: Symbol) -> (i128, i128) {
        let reserve0: i128 = env.storage().instance().get(&pool_id).unwrap_or(0);
        let reserve1: i128 = env.storage().instance().get(&pool_id).unwrap_or(0);
        (reserve0, reserve1)
    }

    pub fn set_reserves(env: Env, pool_id: Symbol, reserve0: i128, reserve1: i128) {
        let reserves_key = Symbol::new(&env, &format!("reserves_{}", pool_id.to_string()));
        env.storage().instance().set(&reserves_key, &(reserve0, reserve1));
    }

    pub fn get_pool_list(env: Env) -> Vec<Val> {
        let mut pools: Vec<Val> = Vec::new(&env);
        let count: u32 = env.storage().instance().get(&Symbol::new(&env, "pool_count")).unwrap_or(0);
        for i in 0..count {
            let pool_id = Symbol::new(&env, &format!("pool_{}", i));
            if let Some(info) = env.storage().instance().get::<_, PoolInfo>(&pool_id) {
                pools.push_back(info.into_val(&env));
            }
        }
        pools
    }
}

#[cfg(test)]
mod test;

