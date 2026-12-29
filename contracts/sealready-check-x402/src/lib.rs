#![no_std]
use soroban_sdk::{contract, contractimpl, token, Address, BytesN, Env};
#[contract] pub struct Contract;
#[contractimpl] impl Contract {
 pub fn __constructor(env: Env, admin: Address, token: Address, beneficiary: Address) {
  env.storage().instance().set(&soroban_sdk::symbol_short!("admin"), &admin);
  env.storage().instance().set(&soroban_sdk::symbol_short!("token"), &token);
  env.storage().instance().set(&soroban_sdk::symbol_short!("benef"), &beneficiary);
  env.storage().instance().set(&soroban_sdk::symbol_short!("held"), &0i128);
  env.storage().instance().set(&soroban_sdk::symbol_short!("paid"), &0i128);
  env.storage().instance().set(&soroban_sdk::symbol_short!("count"), &0u32);
 }
 pub fn deposit(env: Env, from: Address, amount: i128, receipt_hash: BytesN<32>) -> u32 {
  from.require_auth(); assert!(amount > 0);
  let token: Address = env.storage().instance().get(&soroban_sdk::symbol_short!("token")).unwrap();
  token::Client::new(&env, &token).transfer(&from, &env.current_contract_address(), &amount);
  let held: i128 = env.storage().instance().get(&soroban_sdk::symbol_short!("held")).unwrap_or(0);
  let count: u32 = env.storage().instance().get(&soroban_sdk::symbol_short!("count")).unwrap_or(0) + 1;
  env.storage().instance().set(&soroban_sdk::symbol_short!("held"), &(held + amount));
  env.storage().instance().set(&soroban_sdk::symbol_short!("count"), &count);
  env.storage().instance().set(&soroban_sdk::symbol_short!("last"), &receipt_hash);
  env.storage().instance().set(&soroban_sdk::symbol_short!("sender"), &from);
  count
 }
 pub fn release(env: Env, amount: i128) -> i128 {
  let admin: Address = env.storage().instance().get(&soroban_sdk::symbol_short!("admin")).unwrap(); admin.require_auth();
  let held: i128 = env.storage().instance().get(&soroban_sdk::symbol_short!("held")).unwrap_or(0); assert!(amount > 0 && amount <= held);
  let token: Address = env.storage().instance().get(&soroban_sdk::symbol_short!("token")).unwrap();
  let benef: Address = env.storage().instance().get(&soroban_sdk::symbol_short!("benef")).unwrap();
  token::Client::new(&env, &token).transfer(&env.current_contract_address(), &benef, &amount);
  let paid: i128 = env.storage().instance().get(&soroban_sdk::symbol_short!("paid")).unwrap_or(0);
  env.storage().instance().set(&soroban_sdk::symbol_short!("held"), &(held - amount));
  env.storage().instance().set(&soroban_sdk::symbol_short!("paid"), &(paid + amount));
  held - amount
 }
 pub fn refund(env: Env, amount: i128) -> i128 {
  let admin: Address = env.storage().instance().get(&soroban_sdk::symbol_short!("admin")).unwrap(); admin.require_auth();
  let held: i128 = env.storage().instance().get(&soroban_sdk::symbol_short!("held")).unwrap_or(0); assert!(amount > 0 && amount <= held);
  let token: Address = env.storage().instance().get(&soroban_sdk::symbol_short!("token")).unwrap();
  let sender: Address = env.storage().instance().get(&soroban_sdk::symbol_short!("sender")).unwrap();
  token::Client::new(&env, &token).transfer(&env.current_contract_address(), &sender, &amount);
  env.storage().instance().set(&soroban_sdk::symbol_short!("held"), &(held - amount));
  held - amount
 }
 pub fn held(env: Env) -> i128 { env.storage().instance().get(&soroban_sdk::symbol_short!("held")).unwrap_or(0) }
 pub fn paid(env: Env) -> i128 { env.storage().instance().get(&soroban_sdk::symbol_short!("paid")).unwrap_or(0) }
 pub fn receipts(env: Env) -> u32 { env.storage().instance().get(&soroban_sdk::symbol_short!("count")).unwrap_or(0) }
}
