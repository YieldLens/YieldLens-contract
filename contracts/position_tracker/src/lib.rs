#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, Vec, Address, String};

#[contracttype]
pub struct Position {
    pub owner: Address,
    pub pool_id: Symbol,
    pub protocol: Symbol,
    pub liquidity: i128,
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
        let position = Position {
            owner: owner.clone(),
            pool_id: pool_id.clone(),
            protocol: protocol.clone(),
            liquidity,
            entry_timestamp: env.ledger().timestamp(),
            active: true,
        };
        env.storage().instance().set(&position_id, &position);

        // Emit event for backend indexing
        env.events().publish(
            (Symbol::new(&env, "position_registered"),),
            (owner, pool_id, protocol, liquidity),
        );
    }

    pub fn get_user_positions(env: Env, owner: Address) -> Vec<Position> {
        // Placeholder: return empty list for now
        Vec::new(&env)
    }

    pub fn close_position(env: Env, owner: Address, pool_id: Symbol) {
        owner.require_auth();
        let position_id = Symbol::new(&env, &format!("pos_{}_{}", owner.to_string(), pool_id.to_string()));
        if let Some(mut position) = env.storage().instance().get::<_, Position>(&position_id) {
            position.active = false;
            env.storage().instance().set(&position_id, &position);
        }
    }
}

#[cfg(test)]
mod test;
