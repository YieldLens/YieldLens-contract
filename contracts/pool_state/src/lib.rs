#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Symbol, SymbolStr};

#[contract]
pub struct PoolStateContract;

#[contractimpl]
impl PoolStateContract {
    pub fn get_pool_info(env: Env, pool_id: Symbol) -> SymbolStr {
        env.storage().instance().get(&pool_id).unwrap_or(SymbolStr::new(&env, "unknown"))
    }

    pub fn get_pool_balance(env: Env, pool_id: Symbol) -> i128 {
        env.storage().instance().get(&pool_id).unwrap_or(0)
    }

    pub fn get_reserves(env: Env, pool_id: Symbol) -> (i128, i128) {
        let reserve0: i128 = env.storage().instance().get(&Symbol::new(&env, "reserve0")).unwrap_or(0);
        let reserve1: i128 = env.storage().instance().get(&Symbol::new(&env, "reserve1")).unwrap_or(0);
        (reserve0, reserve1)
    }

    pub fn set_pool_info(env: Env, pool_id: Symbol, info: SymbolStr) {
        env.storage().instance().set(&pool_id, &info);
    }
}

#[cfg(test)]
mod test;
