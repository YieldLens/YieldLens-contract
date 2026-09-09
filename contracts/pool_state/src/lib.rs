#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, String, Symbol, Vec, Val, IntoVal};

#[contracttype]
pub struct PoolInfo {
    pub name: String,
    pub token_a: String,
    pub token_b: String,
    pub protocol: String,
    pub fee_bps: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolReserves {
    pub pool_id: Symbol,
    pub reserve0: i128,
    pub reserve1: i128,
}

#[contracttype]
pub enum DataKey {
    Info(Symbol),
    Reserves(Symbol),
    Balance(Symbol),
    PoolIndex(u32),
    PoolCount,
}

#[contract]
pub struct PoolStateContract;


#[contractimpl]
impl PoolStateContract {
    pub fn get_pool_info(env: Env, pool_id: Symbol) -> Option<PoolInfo> {
        env.storage().instance().get(&DataKey::Info(pool_id))
    }

    pub fn set_pool_info(env: Env, pool_id: Symbol, info: PoolInfo) {
        // Register the pool in the enumeration list on first insert
        let key = DataKey::Info(pool_id.clone());
        if !env.storage().instance().has(&key) {
            let count: u32 = env.storage().instance().get(&DataKey::PoolCount).unwrap_or(0);
            env.storage().instance().set(&DataKey::PoolIndex(count), &pool_id);
            env.storage().instance().set(&DataKey::PoolCount, &(count + 1));
        }
        env.storage().instance().set(&key, &info);
    }

    pub fn get_pool_balance(env: Env, pool_id: Symbol) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Balance(pool_id))
            .unwrap_or(0)
    }

    pub fn set_pool_balance(env: Env, pool_id: Symbol, balance: i128) {
        env.storage().instance().set(&DataKey::Balance(pool_id), &balance);
    }

    pub fn get_reserves(env: Env, pool_id: Symbol) -> (i128, i128) {
        env.storage()
            .instance()
            .get(&DataKey::Reserves(pool_id))
            .unwrap_or((0, 0))
    }

    pub fn set_reserves(env: Env, pool_id: Symbol, reserve0: i128, reserve1: i128) {
        env.storage()
            .instance()
            .set(&DataKey::Reserves(pool_id.clone()), &(reserve0, reserve1));

        env.events().publish(
            (Symbol::new(&env, "reserve_updated"), pool_id),
            (reserve0, reserve1),
        );
    }

    pub fn batch_get_pool_reserves(env: Env, pools: Vec<Symbol>) -> Vec<PoolReserves> {
        let mut results = Vec::new(&env);
        for i in 0..pools.len() {
            if let Some(pool_id) = pools.get(i) {
                let (reserve0, reserve1) = Self::get_reserves(env.clone(), pool_id.clone());
                results.push_back(PoolReserves {
                    pool_id,
                    reserve0,
                    reserve1,
                });
            }
        }
        results
    }


    pub fn get_pool_list(env: Env) -> Vec<Val> {
        let mut pools: Vec<Val> = Vec::new(&env);
        let count: u32 = env.storage().instance().get(&DataKey::PoolCount).unwrap_or(0);
        for i in 0..count {
            if let Some(pool_id) = env.storage().instance().get::<_, Symbol>(&DataKey::PoolIndex(i)) {
                if let Some(info) = env.storage().instance().get::<_, PoolInfo>(&DataKey::Info(pool_id)) {
                    pools.push_back(info.into_val(&env));
                }
            }
        }
        pools
    }
}

#[cfg(test)]
mod test;
