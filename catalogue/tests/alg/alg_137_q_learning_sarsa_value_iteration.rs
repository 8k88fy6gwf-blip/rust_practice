use super::*;

#[test]
fn value_iteration_finds_shortest_path_and_policy() {
    let env = GridWorld::new(3, 3, 8);
    assert_eq!(shortest_path_len(&env, 0), Some(4));
    let v = value_iteration(&env, 1e-10, 2000);
    assert_eq!(v[8], 0.0);
    assert!(v[0] < 0.0 && v[0] > -4.5);
    let policy = best_policy(&env, &v);
    let steps = greedy_rollout(&env, &policy, 0, 20).unwrap();
    assert_eq!(steps, 4);
    let mut walled = env.clone();
    walled.add_wall(1);
    assert_eq!(shortest_path_len(&walled, 0), Some(4));
    assert!(walled.is_wall(1));
    assert!(!walled.valid_actions(0).is_empty());
}

#[test]
fn q_learning_and_sarsa_learn_optimal_policy_deterministically() {
    let env = GridWorld::new(3, 3, 8);
    let q1 = q_learning(&env, 0, 1500, 0.2, 0.95, 0.2, 7);
    let q2 = q_learning(&env, 0, 1500, 0.2, 0.95, 0.2, 7);
    assert_eq!(q1, q2);
    let policy = greedy_policy_from_q(&q1);
    let steps = greedy_rollout(&env, &policy, 0, 20).unwrap();
    assert_eq!(steps, 4, "q-learning policy steps {steps}");
    let s1 = sarsa(&env, 0, 2500, 0.2, 0.95, 0.2, 11);
    let s2 = sarsa(&env, 0, 2500, 0.2, 0.95, 0.2, 11);
    assert_eq!(s1, s2);
    let sarsa_policy = greedy_policy_from_q(&s1);
    let s_steps = greedy_rollout(&env, &sarsa_policy, 0, 20).unwrap();
    assert!(s_steps <= 6, "sarsa steps {s_steps}");
}

#[test]
fn walls_and_edge_cases() {
    let mut env = GridWorld::new(2, 2, 3);
    env.add_wall(1);
    let v = value_iteration(&env, 1e-9, 500);
    let policy = best_policy(&env, &v);
    assert_eq!(greedy_rollout(&env, &policy, 0, 10), Some(2));
    assert_eq!(greedy_rollout(&env, &policy, 3, 10), Some(0));
    let blocked = GridWorld::new(1, 1, 0);
    assert_eq!(shortest_path_len(&blocked, 0), Some(0));
    assert_eq!(value_iteration(&blocked, 1e-9, 10), vec![0.0]);
}
