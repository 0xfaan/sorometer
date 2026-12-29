#![no_std]
//! Holds deposits of one Stellar Asset Contract token. Every deposit and
//! withdrawal is a cross-contract call into the token, which instantiates a
//! second contract and is where costs grow fastest.

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Token,
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    /// Sets the token the vault holds. It can't be changed afterwards.
    pub fn __constructor(env: Env, token: Address) {
        env.storage().instance().set(&DataKey::Token, &token);
    }

    /// The token this vault holds.
    pub fn token(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Token)
            .expect("set by the constructor")
    }
}
