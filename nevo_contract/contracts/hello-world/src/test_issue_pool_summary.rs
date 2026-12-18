#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

#[test]
fn pool_summary_handles_missing_optional_fields() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    let sponsor = Address::generate(&env);
    let pool_id = client.create_pool(
        &sponsor,
        &String::from_str(&env, "Summary pool"),
        &String::from_str(&env, "Summary description"),
        &1_000i128,
        &100_000u64,
    );

    let summary = client.get_pool_summary(&pool_id);
    assert_eq!(summary.id, pool_id);
    assert_eq!(summary.title, String::from_str(&env, "Summary pool"));
    assert_eq!(
        summary.description,
        String::from_str(&env, "Summary description")
    );
    assert_eq!(summary.token, None);
    assert_eq!(summary.school, None);
    assert_eq!(summary.donor_count, 0);
    assert_eq!(summary.application_count, 0);
    assert_eq!(summary.deadlines.0, 100_000u64);
}

#[test]
fn pool_summaries_paginate_and_cap_limit() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    let sponsor = Address::generate(&env);

    for i in 0..105u32 {
        client.create_pool(
            &sponsor,
            &String::from_str(&env, "Pool"),
            &String::from_str(&env, "Description"),
            &(i as i128 + 1),
            &100_000u64,
        );
    }

    assert_eq!(client.get_pool_summaries(&0u32, &1_000u32).len(), 100);
    assert_eq!(client.get_pool_summaries(&100u32, &100u32).len(), 5);
    assert_eq!(client.get_pool_summaries(&1_000u32, &10u32).len(), 0);
}

#[test]
fn applications_paginate_and_cap_limit() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    let sponsor = Address::generate(&env);
    let pool_id = client.create_pool(
        &sponsor,
        &String::from_str(&env, "Applications"),
        &String::from_str(&env, "Description"),
        &1_000i128,
        &100_000u64,
    );

    for i in 0..105u32 {
        let student = Address::generate(&env);
        client.apply_to_pool(
            &pool_id,
            &student,
            &String::from_str(&env, &format!("application-{i}")),
        );
    }

    assert_eq!(
        client.get_applications(&pool_id, &0u32, &1_000u32).len(),
        100
    );
    assert_eq!(client.get_applications(&pool_id, &100u32, &100u32).len(), 5);
    assert_eq!(
        client.get_applications(&pool_id, &1_000u32, &10u32).len(),
        0
    );
}
