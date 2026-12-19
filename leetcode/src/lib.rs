#![allow(
    clippy::doc_lazy_continuation,
    clippy::int_plus_one,
    clippy::manual_div_ceil,
    clippy::manual_is_multiple_of,
    clippy::manual_isolate_lowest_one,
    clippy::map_entry,
    clippy::needless_range_loop,
    clippy::new_without_default,
    clippy::ptr_arg,
    clippy::unnecessary_map_or
)]

//! Lean, idiomatic Rust solutions to 100 LeetCode Hard problems.

pub mod p0004_median_of_two_sorted_arrays;
pub mod p0023_merge_k_sorted_lists;
pub mod p0025_reverse_nodes_in_k_group;
pub mod p0032_longest_valid_parentheses;
pub mod p0037_sudoku_solver;
pub mod p0041_first_missing_positive;
pub mod p0042_trapping_rain_water;
pub mod p0051_n_queens;
pub mod p0072_edit_distance;
pub mod p0084_largest_rectangle_in_histogram;
pub mod p0085_maximal_rectangle;
pub mod p0124_binary_tree_maximum_path_sum;
pub mod p0126_word_ladder_ii;
pub mod p0127_word_ladder;
pub mod p0132_palindrome_partitioning_ii;
pub mod p0135_candy;
pub mod p0140_word_break_ii;
pub mod p0149_max_points_on_a_line;
pub mod p0154_find_minimum_in_rotated_sorted_array_ii;
pub mod p0164_maximum_gap;
pub mod p0188_best_time_to_buy_and_sell_stock_iv;
pub mod p0212_word_search_ii;
pub mod p0218_the_skyline_problem;
pub mod p0224_basic_calculator;
pub mod p0233_number_of_digit_one;
pub mod p0239_sliding_window_maximum;
pub mod p0282_expression_add_operators;
pub mod p0295_find_median_from_data_stream;
pub mod p0297_serialize_and_deserialize_binary_tree;
pub mod p0301_remove_invalid_parentheses;
pub mod p0312_burst_balloons;
pub mod p0315_count_of_smaller_numbers_after_self;
pub mod p0321_create_maximum_number;
pub mod p0327_count_of_range_sum;
pub mod p0329_longest_increasing_path_in_a_matrix;
pub mod p0332_reconstruct_itinerary;
pub mod p0336_palindrome_pairs;
pub mod p0352_data_stream_as_disjoint_intervals;
pub mod p0354_russian_doll_envelopes;
pub mod p0381_insert_delete_getrandom_o1_duplicates_allowed;
pub mod p0403_frog_jump;
pub mod p0407_trapping_rain_water_ii;
pub mod p0410_split_array_largest_sum;
pub mod p0432_all_oone_data_structure;
pub mod p0440_k_th_smallest_in_lexicographical_order;
pub mod p0460_lfu_cache;
pub mod p0472_concatenated_words;
pub mod p0480_sliding_window_median;
pub mod p0493_reverse_pairs;
pub mod p0546_remove_boxes;
pub mod p0552_student_attendance_record_ii;
pub mod p0564_find_the_closest_palindrome;
pub mod p0587_erect_the_fence;
pub mod p0600_non_negative_integers_without_consecutive_ones;
pub mod p0632_smallest_range_covering_elements_from_k_lists;
pub mod p0664_strange_printer;
pub mod p0679_24_game;
pub mod p0685_redundant_connection_ii;
pub mod p0689_maximum_sum_of_3_non_overlapping_subarrays;
pub mod p0691_stickers_to_spell_word;
pub mod p0715_range_module;
pub mod p0719_find_k_th_smallest_pair_distance;
pub mod p0726_number_of_atoms;
pub mod p0730_count_different_palindromic_subsequences;
pub mod p0732_my_calendar_iii;
pub mod p0741_cherry_pickup;
pub mod p0765_couples_holding_hands;
pub mod p0778_swim_in_rising_water;
pub mod p0803_bricks_falling_when_hit;
pub mod p0815_bus_routes;
pub mod p0818_race_car;
pub mod p0827_making_a_large_island;
pub mod p0828_count_unique_characters_of_all_substrings_of_a_given_string;
pub mod p0854_k_similar_strings;
pub mod p0862_shortest_subarray_with_sum_at_least_k;
pub mod p0864_shortest_path_to_get_all_keys;
pub mod p0871_minimum_number_of_refueling_stops;
pub mod p0887_super_egg_drop;
pub mod p0895_maximum_frequency_stack;
pub mod p0902_numbers_at_most_n_given_digit_set;
pub mod p0913_cat_and_mouse;
pub mod p0943_find_the_shortest_superstring;
pub mod p0968_binary_tree_cameras;
pub mod p0975_odd_even_jump;
pub mod p0992_subarrays_with_k_different_integers;
pub mod p1044_longest_duplicate_substring;
pub mod p1074_number_of_submatrices_that_sum_to_target;
pub mod p1092_shortest_common_supersequence;
pub mod p1106_parsing_a_boolean_expression;
pub mod p1125_smallest_sufficient_team;
pub mod p1192_critical_connections_in_a_network;
pub mod p1235_maximum_profit_in_job_scheduling;
pub mod p1368_minimum_cost_to_make_at_least_one_valid_path_in_a_grid;
pub mod p1463_cherry_pickup_ii;
pub mod p1723_find_minimum_time_to_finish_all_jobs;
pub mod p1857_largest_color_value_in_a_directed_graph;
pub mod p2141_maximum_running_time_of_n_computers;
pub mod p2376_count_special_integers;
pub mod p2448_minimum_cost_to_make_array_equal;
pub mod p2493_divide_nodes_into_the_maximum_number_of_groups;
