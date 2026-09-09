#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Symbol, Vec, IntoVal, Val};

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

#[contracttype]
pub enum DataKey {
    Position(Address, Symbol),
    UserPositions(Address),
}

#[contract]
pub struct PositionTrackerContract;

#[contractimpl]
impl PositionTrackerContract {
    pub fn register_position(
        env: Env,
        owner: Address,
        pool_id: Symbol,
        protocol: Symbol,
        liquidity: i128,
    ) {
        owner.require_auth();
        let position_id = DataKey::Position(owner.clone(), pool_id.clone());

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
        let user_key = DataKey::UserPositions(owner.clone());
        let mut position_ids: Vec<Val> = env
            .storage()
            .instance()
            .get(&user_key)
            .unwrap_or_else(|| Vec::new(&env));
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
        let position_id = DataKey::Position(owner.clone(), pool_id.clone());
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
        env.storage().instance().get(&DataKey::Position(owner, pool_id))
    }

    pub fn get_user_positions(env: Env, owner: Address) -> Vec<Position> {
        let user_key = DataKey::UserPositions(owner.clone());
        let position_ids: Vec<Val> = env
            .storage()
            .instance()
            .get(&user_key)
            .unwrap_or_else(|| Vec::new(&env));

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
        let position_id = DataKey::Position(owner.clone(), pool_id.clone());
        if let Some(mut position) = env.storage().instance().get::<_, Position>(&position_id) {
            position.active = false;
            env.storage().instance().set(&position_id, &position);

            // Emit close event with pool_id topic
            env.events().publish(
                (Symbol::new(&env, "position_closed"), pool_id),
                (owner,),
            );
        }
    }

    pub fn transfer_position(
        env: Env,
        current_owner: Address,
        new_owner: Address,
        pool_id: Symbol,
    ) {
        current_owner.require_auth();
        let current_key = DataKey::Position(current_owner.clone(), pool_id.clone());
        let new_key = DataKey::Position(new_owner.clone(), pool_id.clone());

        if env.storage().instance().has(&new_key) {
            panic!("recipient already has position in this pool");
        }

        if let Some(mut position) = env.storage().instance().get::<_, Position>(&current_key) {
            if !position.active {
                panic!("cannot transfer inactive position");
            }
            position.owner = new_owner.clone();
            env.storage().instance().remove(&current_key);
            env.storage().instance().set(&new_key, &position);

            // Add to new owner's user positions
            let user_key = DataKey::UserPositions(new_owner.clone());
            let mut position_ids: Vec<Val> = env
                .storage()
                .instance()
                .get(&user_key)
                .unwrap_or_else(|| Vec::new(&env));
            position_ids.push_back(new_key.into_val(&env));
            env.storage().instance().set(&user_key, &position_ids);

            // Emit transfer event
            env.events().publish(
                (Symbol::new(&env, "position_transferred"), pool_id),
                (current_owner, new_owner),
            );
        } else {
            panic!("position does not exist");
        }
    }
}


#[cfg(test)]
mod test;
