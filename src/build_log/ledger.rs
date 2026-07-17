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
fn remaining_build_time_budget(durations: &[i32], budget: i32) -> Vec<i32> {
    let mut remainders = Vec::new();
    let mut cumulative_time = budget;

    for duration in durations {
        cumulative_time = cumulative_time - duration;
        remainders.push(cumulative_time);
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
        fn test_remaining_empty() {
            assert_eq!(remaining_build_time_budget(EMPTY_SLICE, 1000), vec![]);
        }

        #[test]
        fn test_remaining_one_positive() {
            assert_eq!(remaining_build_time_budget(ONE_SLICE, 1000), vec![880]);
        }

        #[test]
        fn test_remaining_one_negative() {
            assert_eq!(remaining_build_time_budget(ONE_SLICE, 100), vec![-20]);
        }

        #[test]
        fn test_remaining_one_zero() {
            assert_eq!(remaining_build_time_budget(ONE_SLICE, 120), vec![0]);
        }

        #[test]
        fn test_remaining_zeros() {
            assert_eq!(remaining_build_time_budget(ZEROES_SLICE, 1000), vec![1000, 880, 880, 580]);
        }

        #[test]
        fn test_remaining_normal() {
            assert_eq!(remaining_build_time_budget(NORMAL_SLICE, 1000), vec![880, 580, -320]);
        }
    }
}


/*
    This function takes in a budget and a list of durations and outputs the first index in that list that exceeds the budget.

    What value are you tracking as you scan the durations?
        I'm tracking how much cumulative time has passed at each duration. 
    What should that value represent before processing durations[i]?
        What budget is remaining after having processed every duration before the current one. 
    What should it represent after processing durations[i]?
        What budget is remaining after having processed every duration before the current one, plus the current one.
    Why is the return type Option<usize>?
        We could have a situation in which none of the durations, either indiviudally or cumulatively, exceeded the budget.
    What should the function return if no target exceeds the budget?
        None
    What should happen for an empty input?
        None would be returned.
    Does reaching the budget exactly count as exceeding it?
        No.
    Can the function return as soon as it finds the answer?
        Yes
    What is the best-case time complexity?
        O(1)
    What is the worst-case time complexity?
        O(n)
    What is the auxiliary space complexity?
        O(1), I just need to keep track of the remaining_memory
    Do you need to create a cumulative-times vector first?
        No, I was going to do that, but I realized it wasn't as efficient, since it made every case worst-case, time complexity-wise, 
        and would require O(n) space complexity instead of O(1)
    Could integer overflow occur while accumulating durations?
        Yes, if I had a really large duration to subtract, my budget is an `i32`, so a big enough 
        number subtracted could definitely cause integer overflow.
    Would using u64 for the running total be safer than u32?
        I'm using i32, since it needs to be able to be negative. But, if I thought I was going to be interacting with really large numbers, 
        it would probably be safer to go to i64.
    What test would distinguish > from >=?
        One that exactly uses up all the budget, but doesn't exceed it.
    What test would verify that the function returns the first exceeding target rather than a later one?
        Having a test that exceeds the budget, and then having durations after that?
    How would the behavior change if I asked for the remaining budget instead of cumulative time?
        I would want to use signed integers so it could go negative, and I would subtract instead of add.
    How would you modify the function to return both the index and the cumulative time at that index?
        I would want to return a tuple, with the first element in the tuple to be the Option<index> and 
        then have the second element be the time.
    How would you change it to return all indices that exceed the budget?
        I would push all the indices whose cumulative_time is over the budget, and then I would not return in the loop, 
        but return at the end with the Vec
    How would you handle durations arriving one at a time as a stream?
        I would set up a stream and do the same functionality, just one at a time instead of with a slice at runtime.
*/
fn first_index_over_budget(durations: &[u32], budget: u32) -> Option<usize> {
    let mut cumulative_time = 0;
    for (index, duration) in durations.iter().enumerate() {
        cumulative_time += duration;
        if cumulative_time > budget {
            return Some(index);
        }
    }
    None
}

#[cfg(test)]
mod first_index_over_tests {
    use super::*;

    const EMPTY_SLICE: &[u32] = &[];
    const ONE_SLICE: &[u32] = &[120];
    const ZEROES_SLICE: &[u32] = &[0, 120, 0, 300];
    const NORMAL_SLICE: &[u32] = &[120, 300, 900];

    #[test]
    fn test_cumulative_empty() {
        assert_eq!(first_index_over_budget(EMPTY_SLICE, 1000), None);
    }

    #[test]
    fn test_cumulative_one_none() {
        assert_eq!(first_index_over_budget(ONE_SLICE, 1000), None);
    }

    #[test]
    fn test_cumulative_one_zeroed() {
        assert_eq!(first_index_over_budget(ONE_SLICE, 120), None);
    }

    #[test]
    fn test_cumulative_one_some() {
        assert_eq!(first_index_over_budget(ONE_SLICE, 100), Some(0));
    }

    #[test]
    fn test_cumulative_zeros_none() {
        assert_eq!(first_index_over_budget(ZEROES_SLICE, 1000), None);
    }

    #[test]
    fn test_cumulative_zeros_some_last() {
        assert_eq!(first_index_over_budget(ZEROES_SLICE, 300), Some(3));
    }

    #[test]
    fn test_cumulative_zeros_some_middle() {
        assert_eq!(first_index_over_budget(ZEROES_SLICE, 110), Some(1));
    }

    #[test]
    fn test_cumulative_zeros_zero_none() {
        assert_eq!(first_index_over_budget(ZEROES_SLICE, 0), Some(1));
    }

    #[test]
    fn test_cumulative_normal_none() {
        assert_eq!(first_index_over_budget(NORMAL_SLICE, 2000), None);
    }

    #[test]
    fn test_cumulative_normal_some_last() {
        assert_eq!(first_index_over_budget(NORMAL_SLICE, 1000), Some(2));
    }

    #[test]
    fn test_cumulative_normal_some_middle() {
        assert_eq!(first_index_over_budget(NORMAL_SLICE, 300), Some(1));
    }

    #[test]
    fn test_cumulative_normal_some_first() {
        assert_eq!(first_index_over_budget(NORMAL_SLICE, 110), Some(0));
    }
}

