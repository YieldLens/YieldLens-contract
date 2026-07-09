#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, Vec, IntoVal, Val, try_vec};

#[contracttype]
pub struct ApySnapshot {
    pub timestamp: u64,
    pub apy_value: u32,
}

#[contract]
pub struct ApyAggregatorContract;

#[contractimpl]
impl ApyAggregatorContract {
    pub fn store_apy_snapshot(env: Env, protocol: Symbol, timestamp: u64, apy_value: u32) {
        let snapshot = ApySnapshot { timestamp, apy_value };
        let key = Symbol::new(&env, &format!("apy_{}_{}", protocol.to_string(), timestamp));
        env.storage().instance().set(&key, &snapshot);

        // Update snapshot count for this protocol
        let count_key = Symbol::new(&env, &format!("count_{}", protocol.to_string()));
        let count: u32 = env.storage().instance().get(&count_key).unwrap_or(0);
        env.storage().instance().set(&count_key, &(count + 1));

        // Update snapshot indices
        let index_key = Symbol::new(&env, &format!("idx_{}_{}", protocol.to_string(), count));
        env.storage().instance().set(&index_key, &key);
    }

    pub fn get_historical_apy(env: Env, protocol: Symbol, count: u32) -> Vec<Val> {
        let mut results: Vec<Val> = Vec::new(&env);
        let count_key = Symbol::new(&env, &format!("count_{}", protocol.to_string()));
        let total: u32 = env.storage().instance().get(&count_key).unwrap_or(0);
        let start = if total > count { total - count } else { 0 };

        for i in start..total {
            let index_key = Symbol::new(&env, &format!("idx_{}_{}", protocol.to_string(), i));
            if let Some(key) = env.storage().instance().get::<_, Symbol>(&index_key) {
                if let Some(snapshot) = env.storage().instance().get::<_, ApySnapshot>(&key) {
                    results.push_back(snapshot.into_val(&env));
                }
            }
        }
        results
    }

    pub fn calculate_average_apy(env: Env, protocol: Symbol) -> Option<u32> {
        let count_key = Symbol::new(&env, &format!("count_{}", protocol.to_string()));
        let total: u32 = env.storage().instance().get(&count_key).unwrap_or(0);
        if total == 0 {
            return None;
        }

        let mut sum: u64 = 0;
        for i in 0..total {
            let index_key = Symbol::new(&env, &format!("idx_{}_{}", protocol.to_string(), i));
            if let Some(key) = env.storage().instance().get::<_, Symbol>(&index_key) {
                if let Some(snapshot) = env.storage().instance().get::<_, ApySnapshot>(&key) {
                    sum += snapshot.apy_value as u64;
                }
            }
        }
        Some((sum / total as u64) as u32)
    }

    pub fn get_protocol_count(env: Env, protocol: Symbol) -> u32 {
        let count_key = Symbol::new(&env, &format!("count_{}", protocol.to_string()));
        env.storage().instance().get(&count_key).unwrap_or(0)
    }
}

#[cfg(test)]
mod test;

