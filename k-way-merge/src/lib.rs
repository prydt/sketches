/// Takes K sorted iterators and returns a single sorted iterator using a loser tree.
pub fn k_way_merge<I, T>(iterables: I) -> impl Iterator<Item = T>
where
    I: IntoIterator,
    I::Item: IntoIterator<Item = T>,
    T: Ord,
{
    LoserTree::new(
        iterables
            .into_iter()
            .map(|it| it.into_iter())
            .collect(),
    )
}

struct LoserTree<T, I> {
    /// losers[0] = overall winner leaf index.
    /// losers[1..n] = internal nodes storing the loser's leaf index.
    losers: Vec<usize>,
    /// Current front element from each leaf. None = exhausted.
    leaves: Vec<Option<T>>,
    /// The iterators (only indices 0..num_real are real).
    iters: Vec<I>,
    /// Number of real iterators (rest are padding).
    num_real: usize,
}

impl<T: Ord, I: Iterator<Item = T>> LoserTree<T, I> {
    fn new(mut iters: Vec<I>) -> Self {
        let k = iters.len();
        if k == 0 {
            return LoserTree {
                losers: vec![],
                leaves: vec![],
                iters: vec![],
                num_real: 0,
            };
        }

        // Pad to next power of 2 for a complete binary tree.
        let n = k.next_power_of_two();

        let mut leaves: Vec<Option<T>> = iters.iter_mut().map(|it| it.next()).collect();
        leaves.resize_with(n, || None);

        // Build the loser tree bottom-up.
        let mut losers = vec![0usize; n];

        if n == 1 {
            // Only one leaf, it's trivially the winner.
            losers[0] = 0;
        } else {
            // winners[i] tracks who wins the subtree rooted at internal node i.
            let mut winners = vec![0usize; n];

            // Internal node i has children 2*i and 2*i+1.
            // When 2*i >= n, children are leaves at positions 2*i-n and 2*i+1-n.
            for i in (1..n).rev() {
                let left;
                let right;
                if 2 * i >= n {
                    left = 2 * i - n;
                    right = 2 * i + 1 - n;
                } else {
                    left = winners[2 * i];
                    right = winners[2 * i + 1];
                }

                if Self::is_less_or_equal(&leaves[left], left, &leaves[right], right) {
                    winners[i] = left;
                    losers[i] = right;
                } else {
                    winners[i] = right;
                    losers[i] = left;
                }
            }
            losers[0] = winners[1];
        }

        LoserTree {
            losers,
            leaves,
            iters,
            num_real: k,
        }
    }

    /// Returns true if leaf `a` with value `va` is <= leaf `b` with value `vb`.
    /// Some(...) < None (exhausted). Among equal values, lower index wins.
    fn is_less_or_equal(va: &Option<T>, a: usize, vb: &Option<T>, b: usize) -> bool {
        match (va, vb) {
            (None, None) => a <= b,
            (None, _) => false,
            (_, None) => true,
            (Some(x), Some(y)) => x < y || (x == y && a <= b),
        }
    }

    /// After updating a leaf, replay the tournament from that leaf to the root.
    fn replay(&mut self, leaf: usize) {
        let n = self.leaves.len();
        // Find the internal node that is the parent of this leaf.
        // Leaf `leaf` corresponds to position `n + leaf` in the 1-indexed tree.
        // Its parent is `(n + leaf) / 2`.
        let mut pos = (n + leaf) / 2;
        let mut winner = leaf;

        while pos > 0 {
            let occupant = self.losers[pos];
            if Self::is_less_or_equal(&self.leaves[occupant], occupant, &self.leaves[winner], winner)
            {
                // occupant wins, current leaf is the loser
                self.losers[pos] = winner;
                winner = occupant;
            } else {
                // current winner wins, occupant is the loser (already stored)
                self.losers[pos] = occupant;
            }
            pos /= 2;
        }
        self.losers[0] = winner;
    }
}

impl<T: Ord, I: Iterator<Item = T>> Iterator for LoserTree<T, I> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.leaves.is_empty() {
            return None;
        }

        let winner = self.losers[0];
        let value = self.leaves[winner].take()?;

        // Advance the winner's iterator (only if it's a real iterator)
        if winner < self.num_real {
            self.leaves[winner] = self.iters[winner].next();
        }

        self.replay(winner);
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input() {
        let result: Vec<i32> = k_way_merge(Vec::<Vec<i32>>::new()).collect();
        assert_eq!(result, vec![]);
    }

    #[test]
    fn single_list() {
        let result: Vec<i32> = k_way_merge(vec![vec![1, 3, 5, 7]]).collect();
        assert_eq!(result, vec![1, 3, 5, 7]);
    }

    #[test]
    fn two_lists() {
        let result: Vec<i32> = k_way_merge(vec![vec![1, 4, 7], vec![2, 3, 6]]).collect();
        assert_eq!(result, vec![1, 2, 3, 4, 6, 7]);
    }

    #[test]
    fn varying_lengths() {
        let result: Vec<i32> = k_way_merge(vec![
            vec![1, 10, 20],
            vec![2],
            vec![3, 5, 7, 9, 11],
            vec![],
        ])
        .collect();
        assert_eq!(result, vec![1, 2, 3, 5, 7, 9, 10, 11, 20]);
    }

    #[test]
    fn with_duplicates() {
        let result: Vec<i32> =
            k_way_merge(vec![vec![1, 2, 3], vec![1, 2, 3], vec![2, 2, 2]]).collect();
        assert_eq!(result, vec![1, 1, 2, 2, 2, 2, 2, 3, 3]);
    }

    #[test]
    fn three_lists() {
        let result: Vec<i32> =
            k_way_merge(vec![vec![1, 4], vec![2, 5], vec![3, 6]]).collect();
        assert_eq!(result, vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn all_empty() {
        let result: Vec<i32> =
            k_way_merge(vec![vec![], vec![], vec![]]).collect();
        assert_eq!(result, vec![]);
    }

    #[test]
    fn five_lists() {
        let result: Vec<i32> = k_way_merge(vec![
            vec![1, 6],
            vec![2, 7],
            vec![3, 8],
            vec![4, 9],
            vec![5, 10],
        ])
        .collect();
        assert_eq!(result, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    }
}

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn merge_equals_sort(
            vecs in prop::collection::vec(
                prop::collection::vec(any::<i32>(), 0..50),
                0..10,
            )
        ) {
            // Sort each input vec to satisfy the precondition
            let sorted_vecs: Vec<Vec<i32>> = vecs
                .into_iter()
                .map(|mut v| { v.sort(); v })
                .collect();

            let mut expected: Vec<i32> = sorted_vecs.iter().flatten().copied().collect();
            expected.sort();

            let result: Vec<i32> = k_way_merge(sorted_vecs).collect();
            prop_assert_eq!(result, expected);
        }
    }
}
