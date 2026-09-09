#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, Vec, IntoVal, Val};

pub const MAX_SNAPSHOTS: u32 = 30;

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
    TotalRecorded(Symbol),
}

#[contract]
pub struct ApyAggregatorContract;

#[contractimpl]
impl ApyAggregatorContract {
    pub fn store_apy_snapshot(env: Env, protocol: Symbol, timestamp: u64, apy_value: u32) {
        let total: u32 = env
            .storage()
            .instance()
            .get(&DataKey::TotalRecorded(protocol.clone()))
            .unwrap_or(0);
        let slot = total % MAX_SNAPSHOTS;

        // If slot was previously occupied, prune the old snapshot from storage
        if let Some(old_ts) = env
            .storage()
            .instance()
            .get::<_, u64>(&DataKey::Index(protocol.clone(), slot))
        {
            env.storage()
                .instance()
                .remove(&DataKey::Snapshot(protocol.clone(), old_ts));
        }

        let snapshot = ApySnapshot { timestamp, apy_value };
        env.storage()
            .instance()
            .set(&DataKey::Snapshot(protocol.clone(), timestamp), &snapshot);

        // Record the snapshot timestamp at circular slot
        env.storage()
            .instance()
            .set(&DataKey::Index(protocol.clone(), slot), &timestamp);

        let active_count = if total + 1 > MAX_SNAPSHOTS {
            MAX_SNAPSHOTS
        } else {
            total + 1
        };
        env.storage()
            .instance()
            .set(&DataKey::Count(protocol.clone()), &active_count);
        env.storage()
            .instance()
            .set(&DataKey::TotalRecorded(protocol.clone()), &(total + 1));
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
        let mut valid_count: u64 = 0;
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
                    valid_count += 1;
                }
            }
        }
        if valid_count == 0 {
            None
        } else {
            Some((sum / valid_count) as u32)
        }
    }

    pub fn get_protocol_count(env: Env, protocol: Symbol) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::Count(protocol))
            .unwrap_or(0)
    }

    pub fn calculate_net_apy(_env: Env, gross_apy: u32, protocol_fee_cut_bps: u32) -> u32 {
        if protocol_fee_cut_bps >= 10_000 {
            return 0;
        }
        let net = (gross_apy as u64) * (10_000 - protocol_fee_cut_bps as u64) / 10_000;
        net as u32
    }

    pub fn calculate_fee_adjusted_apy(
        _env: Env,
        volume_24h: u128,
        tvl: u128,
        fee_tier_bps: u32,
        protocol_fee_cut_bps: u32,
    ) -> u32 {
        if tvl == 0 {
            return 0;
        }
        let total_annual_volume = volume_24h.saturating_mul(365);
        let gross_annual_fee = total_annual_volume.saturating_mul(fee_tier_bps as u128) / 10_000;
        let gross_apy_bps = (gross_annual_fee.saturating_mul(10_000)) / tvl;
        if protocol_fee_cut_bps >= 10_000 {
            return 0;
        }
        let net_apy = gross_apy_bps.saturating_mul((10_000 - protocol_fee_cut_bps) as u128) / 10_000;
        net_apy as u32
    }
}


#[cfg(test)]
mod test;
