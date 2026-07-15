use super::ledger_lib::*;

/*  
    Takes in the durations of builds and returns a Vec that, at every element, contains the 
    total of all the durations up to and including the element at that index in the input. 
*/
fn running_build_total(durations: &[u32]) -> Vec<u32> {
    running_total(durations)
}

#[cfg(test)]
mod running_total_tests {
    use super::*;

    const EMPTY_SLICE: &[u32] = &[];
    const ONE_SLICE: &[u32] = &[120];
    const ZEROES_SLICE: &[u32] = &[0, 120, 0, 300];
    const NORMAL_SLICE: &[u32] = &[120, 300, 900];

    mod running_total_tests {
        use super::*;

        #[test]
        fn test_running_build_total_empty() {
            assert_eq!(running_build_total(EMPTY_SLICE), vec![]);
        }

        #[test]
        fn test_running_build_total_one() {
            assert_eq!(running_build_total(ONE_SLICE), vec![120]);
        }

        #[test]
        fn test_running_build_total_zeroes() {
            assert_eq!(running_build_total(ZEROES_SLICE), vec![0, 120, 120, 420]);
        }

        #[test]
        fn test_running_build_total_normal() {
            assert_eq!(running_build_total(NORMAL_SLICE), vec![120, 420, 1320]);
        }
    }
}

/*
    This function takes in the durations of builds and a budget, and returns a Vec of remaning budget after each build time duration.

    - What is the running invariant?
        That at every point in the execution of this function, the output Vec's length is equal to the number of durations we've processed so far, 
        and budget equals the original budget minus all build times up to and including the current build time duration.
        
    - After processing the loop body, what should be true about the output?
        The output now includes one extra element that is the budget after the build times up to and 
        including the current build time duration have been subtracted from it.
        
    - Should the input slice be mutated?
        No. 
    - What happens on an empty input?
        Returns an empty vec
    - What is the time complexity?
        O(n)
    - What is the space complexity not counting the output?
        O(1)
*/

fn remaining_build_time_budget(durations: &[i32], mut budget: i32) -> Vec<i32> {
    let mut remainders = Vec::new();

    for duration in durations {
        budget = budget - duration;
        remainders.push(budget);
    }
    remainders
}

#[cfg(test)]
mod remaining_budget_tests {
    use super::*;

    const EMPTY_SLICE: &[i32] = &[];
    const ONE_SLICE: &[i32] = &[120];
    const ZEROES_SLICE: &[i32] = &[0, 120, 0, 300];
    const NORMAL_SLICE: &[i32] = &[120, 300, 900];

    mod running_total_tests {
        use super::*;

        #[test]
        fn test_remaining_budget_empty() {
            assert_eq!(remaining_build_time_budget(EMPTY_SLICE, 1000), vec![]);
        }

        #[test]
        fn test_remaining_budget_one_positive() {
            assert_eq!(remaining_build_time_budget(ONE_SLICE, 1000), vec![880]);
        }

        #[test]
        fn test_remaining_budget_one_negative() {
            assert_eq!(remaining_build_time_budget(ONE_SLICE, 100), vec![-20]);
        }

        #[test]
        fn test_remaining_budget_one_zero() {
            assert_eq!(remaining_build_time_budget(ONE_SLICE, 120), vec![0]);
        }

        #[test]
        fn test_remaining_budget_zeros() {
            assert_eq!(remaining_build_time_budget(ZEROES_SLICE, 1000), vec![1000, 880, 880, 580]);
        }

        #[test]
        fn test_remaining_budget_normal() {
            assert_eq!(remaining_build_time_budget(NORMAL_SLICE, 1000), vec![880, 580, -320]);
        }
    }
}


