#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, Vec, Address, String, IntoVal, Val};

#[contracttype]
pub struct Position {
    pub owner: Address,
    pub pool_id: Symbol,
    pub protocol: Symbol,
    pub liquidity: i128,
    pub current_value: i128,
    pub entry_timestamp: u64,
    pub active: bool,
}

#[contract]
pub struct PositionTrackerContract;

#[contractimpl]
impl PositionTrackerContract {
    pub fn register_position(env: Env, owner: Address, pool_id: Symbol, protocol: Symbol, liquidity: i128) {
        owner.require_auth();
        let position_id = Symbol::new(&env, &format!("pos_{}_{}", owner.to_string(), pool_id.to_string()));

        // Check if position already exists
        if env.storage().instance().has(&position_id) {
            panic!("position already exists");
        }

        let position = Position {
            owner: owner.clone(),
            pool_id: pool_id.clone(),
            protocol: protocol.clone(),
            liquidity,
            current_value: liquidity,
            entry_timestamp: env.ledger().timestamp(),
            active: true,
        };
        env.storage().instance().set(&position_id, &position);

        // Track user position IDs
        let user_key = Symbol::new(&env, &format!("user_positions_{}", owner.to_string()));
        let mut position_ids: Vec<Val> = env.storage().instance().get(&user_key).unwrap_or_else(|| Vec::new(&env));
        position_ids.push_back(position_id.into_val(&env));
        env.storage().instance().set(&user_key, &position_ids);

        // Emit event for backend indexing
        env.events().publish(
            (Symbol::new(&env, "position_registered"),),
            (owner, pool_id, protocol, liquidity),
        );
    }

    pub fn update_position(env: Env, owner: Address, pool_id: Symbol, current_value: i128) {
        owner.require_auth();
        let position_id = Symbol::new(&env, &format!("pos_{}_{}", owner.to_string(), pool_id.to_string()));
        if let Some(mut position) = env.storage().instance().get::<_, Position>(&position_id) {
            position.current_value = current_value;
            env.storage().instance().set(&position_id, &position);

            // Emit update event
            env.events().publish(
                (Symbol::new(&env, "position_updated"),),
                (owner, pool_id, current_value),
            );
        }
    }

    pub fn get_position(env: Env, owner: Address, pool_id: Symbol) -> Option<Position> {
        let position_id = Symbol::new(&env, &format!("pos_{}_{}", owner.to_string(), pool_id.to_string()));
        env.storage().instance().get(&position_id)
    }

    pub fn get_user_positions(env: Env, owner: Address) -> Vec<Position> {
        let user_key = Symbol::new(&env, &format!("user_positions_{}", owner.to_string()));
        let position_ids: Vec<Val> = env.storage().instance().get(&user_key).unwrap_or_else(|| Vec::new(&env));
        
        let mut positions: Vec<Position> = Vec::new(&env);
        for i in 0..position_ids.len() {
            if let Some(pos_id) = position_ids.get(i) {
                if let Some(position) = env.storage().instance().get::<_, Position>(&pos_id) {
                    positions.push_back(position);
                }
            }
        }
        positions
    }

    pub fn close_position(env: Env, owner: Address, pool_id: Symbol) {
        owner.require_auth();
        let position_id = Symbol::new(&env, &format!("pos_{}_{}", owner.to_string(), pool_id.to_string()));
        if let Some(mut position) = env.storage().instance().get::<_, Position>(&position_id) {
            position.active = false;
            env.storage().instance().set(&position_id, &position);

            // Emit close event
            env.events().publish(
                (Symbol::new(&env, "position_closed"),),
                (owner, pool_id),
            );
        }
    }
}

#[cfg(test)]
mod test;

