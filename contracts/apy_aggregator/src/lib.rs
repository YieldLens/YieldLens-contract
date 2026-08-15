#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, Vec, IntoVal, Val};

#[contracttype]
pub struct ApySnapshot {
    pub timestamp: u64,
    pub apy_value: u32,
}

#[contracttype]
pub enum DataKey {
    Snapshot(Symbol, u64),
    Count(Symbol),
    Index(Symbol, u32),
}

#[contract]
pub struct ApyAggregatorContract;

#[contractimpl]
impl ApyAggregatorContract {
    pub fn store_apy_snapshot(env: Env, protocol: Symbol, timestamp: u64, apy_value: u32) {
        let snapshot = ApySnapshot { timestamp, apy_value };
        env.storage()
            .instance()
            .set(&DataKey::Snapshot(protocol.clone(), timestamp), &snapshot);

        // Update snapshot count for this protocol
        let count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::Count(protocol.clone()))
            .unwrap_or(0);
        env.storage()
            .instance()
            .set(&DataKey::Count(protocol.clone()), &(count + 1));

        // Record the snapshot index for this protocol
        env.storage()
            .instance()
            .set(&DataKey::Index(protocol, count), &timestamp);
    }

    pub fn get_historical_apy(env: Env, protocol: Symbol, count: u32) -> Vec<Val> {
        let mut results: Vec<Val> = Vec::new(&env);
        let total: u32 = env
            .storage()
            .instance()
            .get(&DataKey::Count(protocol.clone()))
            .unwrap_or(0);
        let start = if total > count { total - count } else { 0 };

        for i in start..total {
            if let Some(timestamp) = env
                .storage()
                .instance()
                .get::<_, u64>(&DataKey::Index(protocol.clone(), i))
            {
                if let Some(snapshot) = env.storage().instance().get::<_, ApySnapshot>(
                    &DataKey::Snapshot(protocol.clone(), timestamp),
                ) {
                    results.push_back(snapshot.into_val(&env));
                }
            }
        }
        results
    }

    pub fn calculate_average_apy(env: Env, protocol: Symbol) -> Option<u32> {
        let total: u32 = env
            .storage()
            .instance()
            .get(&DataKey::Count(protocol.clone()))
            .unwrap_or(0);
        if total == 0 {
            return None;
        }

        let mut sum: u64 = 0;
        for i in 0..total {
            if let Some(timestamp) = env
                .storage()
                .instance()
                .get::<_, u64>(&DataKey::Index(protocol.clone(), i))
            {
                if let Some(snapshot) = env.storage().instance().get::<_, ApySnapshot>(
                    &DataKey::Snapshot(protocol.clone(), timestamp),
                ) {
                    sum += snapshot.apy_value as u64;
                }
            }
        }
        Some((sum / total as u64) as u32)
    }

    pub fn get_protocol_count(env: Env, protocol: Symbol) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::Count(protocol))
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod test;
