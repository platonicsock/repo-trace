/* 
    This file serves as the function library of the log analyzer. 
*/ 

/*  This function takes in a slice of `u32`s and 
    outputs a new Vec of `u32`s. The element at every index of the new set is the total
    sum of the elements at the indices up to and including that index in the old array. 

    Leetcode:
    - What variable represents the running invariant?
        `count` represents the running invariant, which is the total sum so far.
    - After processing in the loop, what should be true about the output vector?
        should have another element in it that is the sum of itself + all previous elements in the old array
    - Should the input slice be mutated?
        no
    - What happens on an empty input?
        the loop will never be run, so the count returned will be 0
    - What is the time complexity?
        O(n), since it's going over every element in the list
    - What is the space complexity not counting the output?
        O(1) without the output (the input is already given to us, 
        so that doesn't count- we're only counting memory that we're needing to allocate in this function)
        It would be O(n) with the output

*/
pub(super) fn running_total(input : &[u32]) -> Vec<u32> {

    let mut count = 0;
    let mut out = Vec::new();

    for &num in input {
        count += num;
        out.push(count);
    }

    out
}

/* 
    This function takes in a slice of `u32`s and returns a `Vec` of `u32`s, in which each element is the maximum amount
    found at that point in the input slice.

    - What variable represents the running invariant?
        `max` represents the running invariant- it always holds the current largest element seen so far in the input.
    - After processing the loop body, what should be true about the output vector?
        it is now updated with a new element, which is the largest element seen so dar from the input.
    - Should the input slice be mutated?
        no
    - What happens on an empty input?
        the if statement won't run, which means there will be no input array indexed access. 
        And then the loop won't run, so it won't be accessed there, and an empty Vec will be returned
    - What is the time complexity?
        O(n)
    - What is the space complexity not counting the output?
        O(1), since the input is already given; it would be O(n) if output was considered.
*/
pub(super) fn max_so_far(input : &[u32]) -> Vec<u32> {
    let mut out = Vec::new();

    if input.is_empty() {
        return out;
    }

    let mut max = input[0];

    for &num in input {
        if max < num {
            max = num;
        }
        out.push(max);
    }

    out
}

/* 
    This function takes in an input slice of `u32`'s and a target number, and returns a number of the elements in the input
    array that matched the target number.

    - What variable represents the running invariant?
        `sum`. It matches the invariant that every iteration of the loop has the 
        current correct number of matches between the elements of the slice and the target so far.
    - After processing the loop body, what should be true about the output?
        It should have the total number of matches between all the elements of the slice and the target number
    - Should the input slice be mutated?
        No.
    - What happens on an empty input?
        `sum` equals 0, and then the loop never runs, and so 0 is returned as the number of matches.
    - What is the time complexity?
        O(n)
    - What is the space complexity not counting the output?
        O(1)
*/
pub(super) fn count_matches(input : &[u32], target : u32) -> usize {
    let mut count = 0;
    for &num in input {
        if num == target {
            count += 1;
        }
    }
    count
}

/* 
    This function takes in a slice of `u32`'s and a target number, and outputs the first index that matches that target number, if it exists. If there are no
    matches, then the function returns a None. 

    - What is the running invariant?
        At every iteration of the loop, no previous elements matched. 
    - After processing the loop body, what should be true about the output?
        If the function has not returned yet, there has been no match, and if it returns, that means this iteration's element matched.
    - Should the input slice be mutated?
        No
    - What happens on an empty input?
        A None is returned.
    - What is the time complexity?
        O(n)
    - What is the space complexity not counting the output?
        O(1)
*/
pub(super) fn first_match_index(input: &[u32], target: u32) -> Option<usize> {
    for (index, &elem) in input.iter().enumerate() {
        if target == elem {
            return Some(index);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY_SLICE: &[u32] = &[];
    const ASC_SLICE: &[u32] = &[1, 2, 3, 4];
    const RAND_SLICE: &[u32] = &[5, 2, 6, 1, 4, 7];
    const ONE_SLICE: &[u32] = &[1];
    const REPEAT_SLICE: &[u32] = &[1, 1, 1, 1];

    mod running_total_tests {
        use super::*;

        #[test]
        fn test_running_total_empty() {
            assert_eq!(running_total(EMPTY_SLICE), vec![]);
        }

        #[test]
        fn test_running_total_normal() {
            assert_eq!(running_total(ASC_SLICE), vec![1, 3, 6, 10]);
        }

        #[test]
        fn test_running_total_one() {
            assert_eq!(running_total(ONE_SLICE), vec![1]);
        }

        #[test]
        fn test_running_total_rand() {
            assert_eq!(running_total(RAND_SLICE), vec![5, 7, 13, 14, 18, 25]);
        }

        #[test]
        fn test_running_total_repeat() {
            assert_eq!(running_total(REPEAT_SLICE), vec![1, 2, 3, 4]);
        }
    }
    
    mod max_so_far_tests {
        use super::*;

        #[test]
        fn test_max_so_far_empty() {
            assert_eq!(max_so_far(EMPTY_SLICE), vec![]);
        }

        #[test]
        fn test_max_so_far_normal() {
            assert_eq!(max_so_far(ASC_SLICE), vec![1, 2, 3, 4]);
        }

        #[test]
        fn test_max_so_far_rand() {
            assert_eq!(max_so_far(RAND_SLICE), vec![5, 5, 6, 6, 6, 7]);
        }

        #[test]
        fn test_max_so_far_one() {
            assert_eq!(max_so_far(ONE_SLICE), vec![1]);
        }

        #[test]
        fn test_max_so_far_repeat() {
            assert_eq!(max_so_far(REPEAT_SLICE), vec![1, 1, 1, 1]);
        }
    }

    mod count_matches_tests {
        use super::*;

        #[test]
        fn test_count_matches_empty() {
            assert_eq!(count_matches(EMPTY_SLICE, 4), 0);
        }

        #[test]
        fn test_count_matches_asc_success_first() {
            assert_eq!(count_matches(ASC_SLICE, 1), 1);
        }
        
        #[test]
        fn test_count_matches_asc_success_middle() {
            assert_eq!(count_matches(ASC_SLICE, 3), 1);
        }
        
        #[test]
        fn test_count_matches_asc_success_end() {
            assert_eq!(count_matches(ASC_SLICE, 4), 1);
        }

        #[test]
        fn test_count_matches_asc_fail() {
            assert_eq!(count_matches(ASC_SLICE, 5), 0);
        }

        #[test]
        fn test_count_matches_rand_success_first() {
            assert_eq!(count_matches(RAND_SLICE, 5), 1);
        }

        #[test]
        fn test_count_matches_rand_success_middle() {
            assert_eq!(count_matches(RAND_SLICE, 1), 1);
        }

        #[test]
        fn test_count_matches_rand_success_end() {
            assert_eq!(count_matches(RAND_SLICE, 7), 1);
        }

        #[test]
        fn test_count_matches_rand_failure() {
            assert_eq!(count_matches(RAND_SLICE, 10), 0);
        }

        #[test]
        fn test_count_matches_repeat_success() {
            assert_eq!(count_matches(REPEAT_SLICE, 1), 4);
        }

        #[test]
        fn test_count_matches_repeat_failure() {
            assert_eq!(count_matches(REPEAT_SLICE, 3), 0);
        }
        
        #[test]
        fn test_count_matches_one_success() {
            assert_eq!(count_matches(ONE_SLICE, 1), 1);
        }

        #[test]
        fn test_count_matches_one_failure() {
            assert_eq!(count_matches(ONE_SLICE, 2), 0);
        }
    }

    mod first_match_index_tests {
        use super::*;

        #[test]
        fn test_match_index_success_first() {
            assert_eq!(first_match_index(ASC_SLICE, 1), Some(0));
        }

        #[test]
        fn test_match_index_success_end() {
            assert_eq!(first_match_index(ASC_SLICE, 4), Some(3));
        }

        #[test]
        fn test_match_index_fail() {
            assert_eq!(first_match_index(ASC_SLICE, 5), None);
        }

        #[test]
        fn test_match_index_fail_empty() {
            assert_eq!(first_match_index(EMPTY_SLICE, 1), None);
        }
    }
}

/*     
    const EMPTY_SLICE: &[u32] = &[];
    const ASC_SLICE: &[u32] = &[1, 2, 3, 4];
    const RAND_SLICE: &[u32] = &[5, 2, 6, 1, 4, 7];
    const ONE_SLICE: &[u32] = &[1];
    const REPEAT_SLICE: &[u32] = &[1, 1, 1, 1]; 
*/


/* 
    This function...

    - What is the running invariant?
        
    - After processing the loop body, what should be true about the output?
        
    - Should the input slice be mutated?
        
    - What happens on an empty input?
        
    - What is the time complexity?
       
    - What is the space complexity not counting the output?
        
*/