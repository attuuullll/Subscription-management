#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, String, Vec};

// Structure to store subscription details
#[contracttype]
#[derive(Clone)]
pub struct Subscription {
    pub sub_id: u64,
    pub user: Address,
    pub service_name: String,
    pub amount: i128,
    pub billing_cycle: u64,  // in seconds (e.g., 2592000 for 30 days)
    pub next_billing: u64,   // timestamp
    pub is_active: bool,
    pub created_at: u64,
}

// Enum for storage keys
#[contracttype]
pub enum DataKey {
    SubCounter,              // Counter for subscription IDs
    Subscription(u64),       // Maps sub_id to Subscription
    UserSubs(Address),       // Maps user address to their subscription IDs
}

#[contract]
pub struct SubscriptionContract;

#[contractimpl]
impl SubscriptionContract {

    // Function to create a new subscription
    pub fn create_subscription(
        env: Env,
        user: Address,
        service_name: String,
        amount: i128,
        billing_cycle: u64,
    ) -> u64 {
        // Verify the user authorization
        user.require_auth();

        // Get and increment subscription counter
        let mut counter: u64 = env.storage().instance().get(&DataKey::SubCounter).unwrap_or(0);
        counter += 1;

        let current_time = env.ledger().timestamp();
        let next_billing = current_time + billing_cycle;

        // Create new subscription
        let subscription = Subscription {
            sub_id: counter,
            user: user.clone(),
            service_name: service_name.clone(),
            amount,
            billing_cycle,
            next_billing,
            is_active: true,
            created_at: current_time,
        };

        // Store subscription
        env.storage().instance().set(&DataKey::Subscription(counter), &subscription);

        // Update user's subscription list
        let mut user_subs: Vec<u64> = env.storage().instance()
            .get(&DataKey::UserSubs(user.clone()))
            .unwrap_or(Vec::new(&env));
        user_subs.push_back(counter);
        env.storage().instance().set(&DataKey::UserSubs(user), &user_subs);

        // Update counter
        env.storage().instance().set(&DataKey::SubCounter, &counter);

        // Extend TTL
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Subscription created with ID: {}", counter);
        counter
    }

    // Function to cancel a subscription
    pub fn cancel_subscription(env: Env, sub_id: u64) {
        // Get subscription
        let mut subscription: Subscription = env.storage().instance()
            .get(&DataKey::Subscription(sub_id))
            .expect("Subscription not found");

        // Verify user authorization
        subscription.user.require_auth();

        // Check if already cancelled
        if !subscription.is_active {
            panic!("Subscription already cancelled");
        }

        // Update subscription status
        subscription.is_active = false;

        // Store updated subscription
        env.storage().instance().set(&DataKey::Subscription(sub_id), &subscription);

        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Subscription {} cancelled", sub_id);
    }

    // Function to modify subscription (change amount or billing cycle)
    pub fn modify_subscription(
        env: Env,
        sub_id: u64,
        new_amount: i128,
        new_billing_cycle: u64,
    ) {
        // Get subscription
        let mut subscription: Subscription = env.storage().instance()
            .get(&DataKey::Subscription(sub_id))
            .expect("Subscription not found");

        // Verify user authorization
        subscription.user.require_auth();

        // Check if subscription is active
        if !subscription.is_active {
            panic!("Cannot modify cancelled subscription");
        }

        // Update subscription details
        subscription.amount = new_amount;
        subscription.billing_cycle = new_billing_cycle;

        // Recalculate next billing date
        let current_time = env.ledger().timestamp();
        subscription.next_billing = current_time + new_billing_cycle;

        // Store updated subscription
        env.storage().instance().set(&DataKey::Subscription(sub_id), &subscription);

        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Subscription {} modified", sub_id);
    }

    // Function to view subscription details
    pub fn view_subscription(env: Env, sub_id: u64) -> Subscription {
        env.storage().instance()
            .get(&DataKey::Subscription(sub_id))
            .unwrap_or(Subscription {
                sub_id: 0,
                user: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
                service_name: String::from_str(&env, "Not Found"),
                amount: 0,
                billing_cycle: 0,
                next_billing: 0,
                is_active: false,
                created_at: 0,
            })
    }
}