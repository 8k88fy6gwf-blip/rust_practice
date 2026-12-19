# LeetCode 100 Hard — Rust

One self-contained, std-only Rust file per problem under `src/`. Each file has a doc comment with the approach and complexity, a LeetCode-style API (`Solution` or the problem's class), and `#[cfg(test)]` tests covering the official examples plus edge cases.

Run everything with:

```sh
cargo test
```

## Study companion

- **[HINTS.md](HINTS.md)** — per-problem hints, patterns, where-else-to-reuse notes, Rust twists, and C/Python contrasts for all 100 problems.
- **[docs/](docs/README.md)** — deep dives on the recurring theory (DP, graphs, monotonic structures, data structure design, strings/tries/automata, bitmask & digit DP, geometry/sweep, backtracking/greedy/games, Rust patterns) with Rust-specific guidance.
- **[walkthroughs/](walkthroughs/README.md)** — full intuition → correctness → complexity → Rust notes for all 100 problems.
- **[easy_medium/](easy_medium/README.md)** — runnable std-only Rust solutions + tests for the entire Easy/Medium ladder (192 problems).
- **[EASY_MEDIUM_LADDER.md](EASY_MEDIUM_LADDER.md)** — 192 Easy/Medium problems by topic to build foundations before the Hard set.
- **[PROGRESS_TRACKER.md](PROGRESS_TRACKER.md)** — 8-week plan, confidence matrix, spaced-repetition schedule.
- **[MOCK_SETS.md](MOCK_SETS.md)** — timed coding and full-loop mock interview sets.
- **[FLASHCARDS.md](FLASHCARDS.md)** — algorithm + Rust flashcards for daily recall / Anki.
- **[SCORECARDS.md](SCORECARDS.md)** — coding, Rust-language, and project/system-design mock rubrics.
- **[POSTMORTEM.md](POSTMORTEM.md)** — mistake taxonomy and log templates.
- **[CROSS_LANGUAGE.md](CROSS_LANGUAGE.md)** — same 10 problems in C, Python, and Rust side by side.

Related: **[../interview/](../interview/README.md)** for Rust language interview prep and **[../projects/](../projects/README.md)** for hands-on projects.

## Problems (100)

| # | Problem | File |
|---:|---|---|
| 1 | 4. Median of Two Sorted Arrays | [`src/p0004_median_of_two_sorted_arrays.rs`](src/p0004_median_of_two_sorted_arrays.rs) |
| 2 | 23. Merge k Sorted Lists | [`src/p0023_merge_k_sorted_lists.rs`](src/p0023_merge_k_sorted_lists.rs) |
| 3 | 25. Reverse Nodes in k-Group | [`src/p0025_reverse_nodes_in_k_group.rs`](src/p0025_reverse_nodes_in_k_group.rs) |
| 4 | 32. Longest Valid Parentheses | [`src/p0032_longest_valid_parentheses.rs`](src/p0032_longest_valid_parentheses.rs) |
| 5 | 37. Sudoku Solver | [`src/p0037_sudoku_solver.rs`](src/p0037_sudoku_solver.rs) |
| 6 | 41. First Missing Positive | [`src/p0041_first_missing_positive.rs`](src/p0041_first_missing_positive.rs) |
| 7 | 42. Trapping Rain Water | [`src/p0042_trapping_rain_water.rs`](src/p0042_trapping_rain_water.rs) |
| 8 | 51. N-Queens | [`src/p0051_n_queens.rs`](src/p0051_n_queens.rs) |
| 9 | 72. Edit Distance | [`src/p0072_edit_distance.rs`](src/p0072_edit_distance.rs) |
| 10 | 84. Largest Rectangle in Histogram | [`src/p0084_largest_rectangle_in_histogram.rs`](src/p0084_largest_rectangle_in_histogram.rs) |
| 11 | 0085. Maximal Rectangle | [`src/p0085_maximal_rectangle.rs`](src/p0085_maximal_rectangle.rs) |
| 12 | 0124. Binary Tree Maximum Path Sum | [`src/p0124_binary_tree_maximum_path_sum.rs`](src/p0124_binary_tree_maximum_path_sum.rs) |
| 13 | 0126. Word Ladder II | [`src/p0126_word_ladder_ii.rs`](src/p0126_word_ladder_ii.rs) |
| 14 | 0127. Word Ladder | [`src/p0127_word_ladder.rs`](src/p0127_word_ladder.rs) |
| 15 | 0132. Palindrome Partitioning II | [`src/p0132_palindrome_partitioning_ii.rs`](src/p0132_palindrome_partitioning_ii.rs) |
| 16 | 0135. Candy | [`src/p0135_candy.rs`](src/p0135_candy.rs) |
| 17 | 0140. Word Break II | [`src/p0140_word_break_ii.rs`](src/p0140_word_break_ii.rs) |
| 18 | 0149. Max Points on a Line | [`src/p0149_max_points_on_a_line.rs`](src/p0149_max_points_on_a_line.rs) |
| 19 | 0154. Find Minimum in Rotated Sorted Array II | [`src/p0154_find_minimum_in_rotated_sorted_array_ii.rs`](src/p0154_find_minimum_in_rotated_sorted_array_ii.rs) |
| 20 | 0164. Maximum Gap | [`src/p0164_maximum_gap.rs`](src/p0164_maximum_gap.rs) |
| 21 | 188. Best Time to Buy and Sell Stock IV | [`src/p0188_best_time_to_buy_and_sell_stock_iv.rs`](src/p0188_best_time_to_buy_and_sell_stock_iv.rs) |
| 22 | 212. Word Search II | [`src/p0212_word_search_ii.rs`](src/p0212_word_search_ii.rs) |
| 23 | 218. The Skyline Problem | [`src/p0218_the_skyline_problem.rs`](src/p0218_the_skyline_problem.rs) |
| 24 | 224. Basic Calculator | [`src/p0224_basic_calculator.rs`](src/p0224_basic_calculator.rs) |
| 25 | 233. Number of Digit One | [`src/p0233_number_of_digit_one.rs`](src/p0233_number_of_digit_one.rs) |
| 26 | 239. Sliding Window Maximum | [`src/p0239_sliding_window_maximum.rs`](src/p0239_sliding_window_maximum.rs) |
| 27 | 282. Expression Add Operators | [`src/p0282_expression_add_operators.rs`](src/p0282_expression_add_operators.rs) |
| 28 | 295. Find Median from Data Stream | [`src/p0295_find_median_from_data_stream.rs`](src/p0295_find_median_from_data_stream.rs) |
| 29 | 297. Serialize and Deserialize Binary Tree | [`src/p0297_serialize_and_deserialize_binary_tree.rs`](src/p0297_serialize_and_deserialize_binary_tree.rs) |
| 30 | 301. Remove Invalid Parentheses | [`src/p0301_remove_invalid_parentheses.rs`](src/p0301_remove_invalid_parentheses.rs) |
| 31 | 312. Burst Balloons | [`src/p0312_burst_balloons.rs`](src/p0312_burst_balloons.rs) |
| 32 | 315. Count of Smaller Numbers After Self | [`src/p0315_count_of_smaller_numbers_after_self.rs`](src/p0315_count_of_smaller_numbers_after_self.rs) |
| 33 | 321. Create Maximum Number | [`src/p0321_create_maximum_number.rs`](src/p0321_create_maximum_number.rs) |
| 34 | 327. Count of Range Sum | [`src/p0327_count_of_range_sum.rs`](src/p0327_count_of_range_sum.rs) |
| 35 | 329. Longest Increasing Path in a Matrix | [`src/p0329_longest_increasing_path_in_a_matrix.rs`](src/p0329_longest_increasing_path_in_a_matrix.rs) |
| 36 | 332. Reconstruct Itinerary | [`src/p0332_reconstruct_itinerary.rs`](src/p0332_reconstruct_itinerary.rs) |
| 37 | 336. Palindrome Pairs | [`src/p0336_palindrome_pairs.rs`](src/p0336_palindrome_pairs.rs) |
| 38 | 352. Data Stream as Disjoint Intervals | [`src/p0352_data_stream_as_disjoint_intervals.rs`](src/p0352_data_stream_as_disjoint_intervals.rs) |
| 39 | 354. Russian Doll Envelopes | [`src/p0354_russian_doll_envelopes.rs`](src/p0354_russian_doll_envelopes.rs) |
| 40 | 381. Insert Delete GetRandom O(1) - Duplicates allowed | [`src/p0381_insert_delete_getrandom_o1_duplicates_allowed.rs`](src/p0381_insert_delete_getrandom_o1_duplicates_allowed.rs) |
| 41 | 403. Frog Jump | [`src/p0403_frog_jump.rs`](src/p0403_frog_jump.rs) |
| 42 | 407. Trapping Rain Water II | [`src/p0407_trapping_rain_water_ii.rs`](src/p0407_trapping_rain_water_ii.rs) |
| 43 | 410. Split Array Largest Sum | [`src/p0410_split_array_largest_sum.rs`](src/p0410_split_array_largest_sum.rs) |
| 44 | 432. All O`one Data Structure | [`src/p0432_all_oone_data_structure.rs`](src/p0432_all_oone_data_structure.rs) |
| 45 | 440. K-th Smallest in Lexicographical Order | [`src/p0440_k_th_smallest_in_lexicographical_order.rs`](src/p0440_k_th_smallest_in_lexicographical_order.rs) |
| 46 | 460. LFU Cache | [`src/p0460_lfu_cache.rs`](src/p0460_lfu_cache.rs) |
| 47 | 472. Concatenated Words | [`src/p0472_concatenated_words.rs`](src/p0472_concatenated_words.rs) |
| 48 | 480. Sliding Window Median | [`src/p0480_sliding_window_median.rs`](src/p0480_sliding_window_median.rs) |
| 49 | 493. Reverse Pairs | [`src/p0493_reverse_pairs.rs`](src/p0493_reverse_pairs.rs) |
| 50 | 546. Remove Boxes | [`src/p0546_remove_boxes.rs`](src/p0546_remove_boxes.rs) |
| 51 | 552. Student Attendance Record II | [`src/p0552_student_attendance_record_ii.rs`](src/p0552_student_attendance_record_ii.rs) |
| 52 | 564. Find the Closest Palindrome | [`src/p0564_find_the_closest_palindrome.rs`](src/p0564_find_the_closest_palindrome.rs) |
| 53 | 587. Erect the Fence | [`src/p0587_erect_the_fence.rs`](src/p0587_erect_the_fence.rs) |
| 54 | 600. Non-negative Integers without Consecutive Ones | [`src/p0600_non_negative_integers_without_consecutive_ones.rs`](src/p0600_non_negative_integers_without_consecutive_ones.rs) |
| 55 | 632. Smallest Range Covering Elements from K Lists | [`src/p0632_smallest_range_covering_elements_from_k_lists.rs`](src/p0632_smallest_range_covering_elements_from_k_lists.rs) |
| 56 | 664. Strange Printer | [`src/p0664_strange_printer.rs`](src/p0664_strange_printer.rs) |
| 57 | 679. 24 Game | [`src/p0679_24_game.rs`](src/p0679_24_game.rs) |
| 58 | 685. Redundant Connection II | [`src/p0685_redundant_connection_ii.rs`](src/p0685_redundant_connection_ii.rs) |
| 59 | 689. Maximum Sum of 3 Non-Overlapping Subarrays | [`src/p0689_maximum_sum_of_3_non_overlapping_subarrays.rs`](src/p0689_maximum_sum_of_3_non_overlapping_subarrays.rs) |
| 60 | 691. Stickers to Spell Word | [`src/p0691_stickers_to_spell_word.rs`](src/p0691_stickers_to_spell_word.rs) |
| 61 | 0715. Range Module | [`src/p0715_range_module.rs`](src/p0715_range_module.rs) |
| 62 | 0719. Find K-th Smallest Pair Distance | [`src/p0719_find_k_th_smallest_pair_distance.rs`](src/p0719_find_k_th_smallest_pair_distance.rs) |
| 63 | 0726. Number of Atoms | [`src/p0726_number_of_atoms.rs`](src/p0726_number_of_atoms.rs) |
| 64 | 0730. Count Different Palindromic Subsequences | [`src/p0730_count_different_palindromic_subsequences.rs`](src/p0730_count_different_palindromic_subsequences.rs) |
| 65 | 0732. My Calendar III | [`src/p0732_my_calendar_iii.rs`](src/p0732_my_calendar_iii.rs) |
| 66 | 0741. Cherry Pickup | [`src/p0741_cherry_pickup.rs`](src/p0741_cherry_pickup.rs) |
| 67 | 0765. Couples Holding Hands | [`src/p0765_couples_holding_hands.rs`](src/p0765_couples_holding_hands.rs) |
| 68 | 0778. Swim in Rising Water | [`src/p0778_swim_in_rising_water.rs`](src/p0778_swim_in_rising_water.rs) |
| 69 | 0803. Bricks Falling When Hit | [`src/p0803_bricks_falling_when_hit.rs`](src/p0803_bricks_falling_when_hit.rs) |
| 70 | 0815. Bus Routes | [`src/p0815_bus_routes.rs`](src/p0815_bus_routes.rs) |
| 71 | 818. Race Car | [`src/p0818_race_car.rs`](src/p0818_race_car.rs) |
| 72 | 827. Making A Large Island | [`src/p0827_making_a_large_island.rs`](src/p0827_making_a_large_island.rs) |
| 73 | 828. Count Unique Characters of All Substrings of a Given String | [`src/p0828_count_unique_characters_of_all_substrings_of_a_given_string.rs`](src/p0828_count_unique_characters_of_all_substrings_of_a_given_string.rs) |
| 74 | 854. K-Similar Strings | [`src/p0854_k_similar_strings.rs`](src/p0854_k_similar_strings.rs) |
| 75 | 862. Shortest Subarray with Sum at Least K | [`src/p0862_shortest_subarray_with_sum_at_least_k.rs`](src/p0862_shortest_subarray_with_sum_at_least_k.rs) |
| 76 | 864. Shortest Path to Get All Keys | [`src/p0864_shortest_path_to_get_all_keys.rs`](src/p0864_shortest_path_to_get_all_keys.rs) |
| 77 | 871. Minimum Number of Refueling Stops | [`src/p0871_minimum_number_of_refueling_stops.rs`](src/p0871_minimum_number_of_refueling_stops.rs) |
| 78 | 887. Super Egg Drop | [`src/p0887_super_egg_drop.rs`](src/p0887_super_egg_drop.rs) |
| 79 | 895. Maximum Frequency Stack | [`src/p0895_maximum_frequency_stack.rs`](src/p0895_maximum_frequency_stack.rs) |
| 80 | 902. Numbers At Most N Given Digit Set | [`src/p0902_numbers_at_most_n_given_digit_set.rs`](src/p0902_numbers_at_most_n_given_digit_set.rs) |
| 81 | 913. Cat and Mouse | [`src/p0913_cat_and_mouse.rs`](src/p0913_cat_and_mouse.rs) |
| 82 | 943. Find the Shortest Superstring | [`src/p0943_find_the_shortest_superstring.rs`](src/p0943_find_the_shortest_superstring.rs) |
| 83 | 968. Binary Tree Cameras | [`src/p0968_binary_tree_cameras.rs`](src/p0968_binary_tree_cameras.rs) |
| 84 | 975. Odd Even Jump | [`src/p0975_odd_even_jump.rs`](src/p0975_odd_even_jump.rs) |
| 85 | 992. Subarrays with K Different Integers | [`src/p0992_subarrays_with_k_different_integers.rs`](src/p0992_subarrays_with_k_different_integers.rs) |
| 86 | 1044. Longest Duplicate Substring | [`src/p1044_longest_duplicate_substring.rs`](src/p1044_longest_duplicate_substring.rs) |
| 87 | 1074. Number of Submatrices That Sum to Target | [`src/p1074_number_of_submatrices_that_sum_to_target.rs`](src/p1074_number_of_submatrices_that_sum_to_target.rs) |
| 88 | 1092. Shortest Common Supersequence | [`src/p1092_shortest_common_supersequence.rs`](src/p1092_shortest_common_supersequence.rs) |
| 89 | 1106. Parsing A Boolean Expression | [`src/p1106_parsing_a_boolean_expression.rs`](src/p1106_parsing_a_boolean_expression.rs) |
| 90 | 1125. Smallest Sufficient Team | [`src/p1125_smallest_sufficient_team.rs`](src/p1125_smallest_sufficient_team.rs) |
| 91 | 1192. Critical Connections in a Network | [`src/p1192_critical_connections_in_a_network.rs`](src/p1192_critical_connections_in_a_network.rs) |
| 92 | 1235. Maximum Profit in Job Scheduling | [`src/p1235_maximum_profit_in_job_scheduling.rs`](src/p1235_maximum_profit_in_job_scheduling.rs) |
| 93 | 1368. Minimum Cost to Make at Least One Valid Path in a Grid | [`src/p1368_minimum_cost_to_make_at_least_one_valid_path_in_a_grid.rs`](src/p1368_minimum_cost_to_make_at_least_one_valid_path_in_a_grid.rs) |
| 94 | 1463. Cherry Pickup II | [`src/p1463_cherry_pickup_ii.rs`](src/p1463_cherry_pickup_ii.rs) |
| 95 | 1723. Find Minimum Time to Finish All Jobs | [`src/p1723_find_minimum_time_to_finish_all_jobs.rs`](src/p1723_find_minimum_time_to_finish_all_jobs.rs) |
| 96 | 1857. Largest Color Value in a Directed Graph | [`src/p1857_largest_color_value_in_a_directed_graph.rs`](src/p1857_largest_color_value_in_a_directed_graph.rs) |
| 97 | 2141. Maximum Running Time of N Computers | [`src/p2141_maximum_running_time_of_n_computers.rs`](src/p2141_maximum_running_time_of_n_computers.rs) |
| 98 | 2376. Count Special Integers | [`src/p2376_count_special_integers.rs`](src/p2376_count_special_integers.rs) |
| 99 | 2448. Minimum Cost to Make Array Equal | [`src/p2448_minimum_cost_to_make_array_equal.rs`](src/p2448_minimum_cost_to_make_array_equal.rs) |
| 100 | 2493. Divide Nodes Into the Maximum Number of Groups | [`src/p2493_divide_nodes_into_the_maximum_number_of_groups.rs`](src/p2493_divide_nodes_into_the_maximum_number_of_groups.rs) |
