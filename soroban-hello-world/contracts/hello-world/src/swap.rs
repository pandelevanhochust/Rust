use soroban_sdk::{
    contract, contractimpl, token, Address, Env,
};

#[contract]
pub struct TokenSwap;

#[contractimpl]
impl TokenSwap {
    // Initialize liquidity pool with initial token amounts
    pub fn initialize(
        env: Env,
        token_a: Address,
        token_b: Address,
    ) -> Result<(), Error> {
        // Ensure contract isn't already initialized
        if env.storage().instance().has(&DataKey::Initialized) {
            return Err(Error::AlreadyInitialized);
        }

        // Store token addresses
        env.storage().instance().set(&DataKey::TokenA, &token_a);
        env.storage().instance().set(&DataKey::TokenB, &token_b);
        env.storage().instance().set(&DataKey::Initialized, &true);

        Ok(())
    }

    // Perform token swap
    pub fn swap(
        env: Env,
        from_token: Address,
        to_token: Address,
        amount: i128,
    ) -> Result<i128, Error> {
        // Check if the contract is initialized
        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(Error::NotInitialized);
        }

        // Verify tokens are valid
        let token_a: Address = env.storage().instance().get(&DataKey::TokenA).unwrap();
        let token_b: Address = env.storage().instance().get(&DataKey::TokenB).unwrap();

        if (from_token != token_a && from_token != token_b) 
            || (to_token != token_a && to_token != token_b) 
            || from_token == to_token {
            return Err(Error::InvalidToken);
        }

        // Get client for both tokens
        let token_client_from = token::Client::new(&env, &from_token);
        let token_client_to = token::Client::new(&env, &to_token);

        // Get the contract's address
        let contract = env.current_contract_address();

        // Get balance of input token in the contract
        let pool_from_balance = token_client_from.balance(&contract);
        let pool_to_balance = token_client_to.balance(&contract);

        // Calculate swap amount using constant product formula (x * y = k)
        let out_amount = calculate_output_amount(amount, pool_from_balance, pool_to_balance)?;

        // Transfer tokens from user to contract
        token_client_from.transfer(
            &env.current_contract_address(),
            &contract,
            &amount,
        );

        // Transfer tokens from contract to user
        token_client_to.transfer(
            &contract,
            &env.current_contract_address(),
            &out_amount,
        );

        Ok(out_amount)
    }

    // Calculate output amount based on constant product formula
    fn calculate_output_amount(
        in_amount: i128,
        pool_from_balance: i128,
        pool_to_balance: i128,
    ) -> Result<i128, Error> {
        // Using constant product formula: (x + dx)(y - dy) = xy
        // where dx is input amount and dy is output amount
        if in_amount <= 0 || pool_from_balance <= 0 || pool_to_balance <= 0 {
            return Err(Error::InvalidAmount);
        }

        let constant_product = pool_from_balance * pool_to_balance;
        let new_from_balance = pool_from_balance + in_amount;
        let new_to_balance = constant_product / new_from_balance;
        let out_amount = pool_to_balance - new_to_balance;

        // Add a small slippage tolerance (0.3%)
        let out_amount = (out_amount * 997) / 1000;

        if out_amount <= 0 {
            return Err(Error::InsufficientLiquidity);
        }

        Ok(out_amount)
    }
}

#[derive(Debug)]
pub enum Error {
    AlreadyInitialized,
    NotInitialized,
    InvalidToken,
    InvalidAmount,
    InsufficientLiquidity,
}

#[derive(Copy, Clone)]
pub enum DataKey {
    Initialized,
    TokenA,
    TokenB,
}
