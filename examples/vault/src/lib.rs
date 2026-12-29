#![no_std]
//! Holds deposits of one Stellar Asset Contract token. Every deposit and
//! withdrawal is a cross-contract call into the token, which instantiates a
//! second contract and is where costs grow fastest.

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    /// Amounts must be positive.
    InvalidAmount = 1,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Token,
    /// What an account has deposited and not yet withdrawn.
    Balance(Address),
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    /// Sets the token the vault holds. It can't be changed afterwards.
    pub fn __constructor(env: Env, token: Address) {
        env.storage().instance().set(&DataKey::Token, &token);
    }

    /// Moves `amount` of the token from `from` into the vault and returns
    /// `from`'s new balance in the vault.
    pub fn deposit(env: Env, from: Address, amount: i128) -> Result<i128, Error> {
        from.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let vault = env.current_contract_address();
        token::Client::new(&env, &Self::token(env.clone())).transfer(&from, &vault, &amount);
        let balance = Self::balance(env.clone(), from.clone()) + amount;
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from), &balance);
        Ok(balance)
    }

    /// What `of` has deposited and not yet withdrawn.
    pub fn balance(env: Env, of: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(of))
            .unwrap_or(0)
    }

    /// The token this vault holds.
    pub fn token(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Token)
            .expect("set by the constructor")
    }
}
