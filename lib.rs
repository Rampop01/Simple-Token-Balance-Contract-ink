#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod simple_token {
    use ink::storage::Mapping;

    ///The storage to Stores all token balances 
    #[ink(storage)]
    pub struct SimpleToken {
        /// Maps each account to their token balance
        balances: Mapping<AccountId, u128>,
        /// The owner who can mint new tokens
        owner: AccountId,
        /// Total supply of tokens
        total_supply: u128,
    }

    /// Custom errors 
    #[derive(Debug, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum Error {
        InsufficientBalance,
        NotOwner,
        SelfTransfer,
        Overflow,
    }

    /// Events to notify users
    #[ink(event)]
    pub struct Transfer {
        #[ink(topic)]
        from: Option<AccountId>,
        #[ink(topic)]
        to: AccountId,
        value: u128,
    }

    #[ink(event)]
    pub struct Mint {
        #[ink(topic)]
        to: AccountId,
        value: u128,
    }

    impl SimpleToken {
        /// The creator is the owner
        #[ink(constructor)]
        pub fn new() -> Self {
            let caller = Self::env().caller();
            Self {
                balances: Mapping::default(),
                owner: caller,
                total_supply: 0,
            }
        }

        /// Mint new tokens like printing new money 
        #[ink(message)]
        pub fn mint(&mut self, to: AccountId, amount: u128) -> Result<(), Error> {
            // confirm the caller
            let caller = self.env().caller();
            if caller != self.owner {
                return Err(Error::NotOwner);
            }

            // Get current balance and return zero if its 0
            let current_balance = self.balances.get(to).unwrap_or(0);
            
            // Add the new tokens
            let new_balance = current_balance.checked_add(amount).ok_or(Error::Overflow)?;
            self.balances.insert(to, &new_balance);
            
            // Update total supply
            self.total_supply = self.total_supply.checked_add(amount).ok_or(Error::Overflow)?;

            // Emit event like sending a receipt
            self.env().emit_event(Mint { to, value: amount });

            Ok(())
        }

        /// Check the balance
        #[ink(message)]
        pub fn balance_of(&self, account: AccountId) -> u128 {
            self.balances.get(account).unwrap_or(0)
        }

        /// Transfer tokens    
        #[ink(message)]
        pub fn transfer(&mut self, to: AccountId, amount: u128) -> Result<(), Error> {
            let caller = self.env().caller();

            if caller == to {
                return Err(Error::SelfTransfer);
            }

            // Check if there is enough token
            let from_balance = self.balance_of(caller);
            if from_balance < amount {
                return Err(Error::InsufficientBalance);
            }
            
            let new_from_balance = from_balance.checked_sub(amount).ok_or(Error::Overflow)?;
            self.balances.insert(caller, &new_from_balance);

            // Add to receiver
            let to_balance = self.balance_of(to);
            let new_to_balance = to_balance.checked_add(amount).ok_or(Error::Overflow)?;
            self.balances.insert(to, &new_to_balance);

            // Emit transfer event
            self.env().emit_event(Transfer {
                from: Some(caller),
                to,
                value: amount,
            });

            Ok(())
        }

        /// Get the total supply of tokens
        #[ink(message)]
        pub fn total_supply(&self) -> u128 {
            self.total_supply
        }

        /// Get the owner address
        #[ink(message)]
        pub fn owner(&self) -> AccountId {
            self.owner
        }
    }
    
}