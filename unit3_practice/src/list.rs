//! A small teaching list: Empty / Node corresponds to nil / cons.
//! Operations borrow their input and return new list values.
//! This Box version copies nodes when retaining an old version; it is not
//! the optimized Rc implementation that shares unchanged nodes.
//! Use modest inputs: cloning, map, fold_right, remove and dropping are recursive.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum List<T> {
    Empty,
    Node(T, Box<List<T>>),
}

impl<T> Default for List<T> {
    fn default() -> Self {
        Self::Empty
    }
}

impl<T> List<T> {
    pub fn new() -> Self {
        Self::Empty
    }

    /// Construct a list from one value and an owned tail.
    pub fn cons(value: T, rest: Self) -> Self {
        Self::Node(value, Box::new(rest))
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }

    pub fn head(&self) -> Option<&T> {
        match self {
            Self::Empty => None,
            Self::Node(value, _) => Some(value),
        }
    }

    pub fn tail(&self) -> Option<&Self> {
        match self {
            Self::Empty => None,
            Self::Node(_, rest) => Some(rest.as_ref()),
        }
    }

    pub fn len(&self) -> usize {
        let mut length = 0;
        let mut current = self;
        while let Self::Node(_, rest) = current {
            length += 1;
            current = rest;
        }
        length
    }

    /// Right fold: [a,b,c] becomes combine(a, combine(b, combine(c, base))).
    /// This matches the recursive reduce shape in Hughes's paper.
    /// Iterator::fold, by contrast, is a left fold.
    pub fn fold_right<B, F>(&self, base: B, combine: F) -> B
    where
        F: Fn(&T, B) -> B,
    {
        fn go<T, B, F>(list: &List<T>, base: B, combine: &F) -> B
        where
            F: Fn(&T, B) -> B,
        {
            match list {
                List::Empty => base,
                List::Node(value, rest) => combine(value, go(rest, base, combine)),
            }
        }
        go(self, base, &combine)
    }

    pub fn map<U, F>(&self, transform: F) -> List<U>
    where
        F: Fn(&T) -> U,
    {
        self.fold_right(List::Empty, |value, rest| List::cons(transform(value), rest))
    }
}

impl<T: Clone> List<T> {
    /// Insert at the FRONT. The original stays available and unchanged.
    /// O(n) node copies in this teaching implementation.
    pub fn insert(&self, value: T) -> Self {
        Self::Node(value, Box::new(self.clone()))
    }

    /// Return a reversed list without changing self. O(n) work and new nodes.
    pub fn reverse(&self) -> Self {
        let mut result = Self::Empty;
        let mut current = self;
        while let Self::Node(value, rest) = current {
            result = Self::Node(value.clone(), Box::new(result));
            current = rest;
        }
        result
    }

    /// Convenient for inspecting values and writing behaviour-based tests.
    pub fn to_vec(&self) -> Vec<T> {
        let mut values = Vec::new();
        let mut current = self;
        while let Self::Node(value, rest) = current {
            values.push(value.clone());
            current = rest;
        }
        values
    }
}

impl<T: Clone + PartialEq> List<T> {
    /// Remove only the FIRST matching value. Missing values leave contents equal.
    pub fn remove(&self, target: &T) -> Self {
        match self {
            Self::Empty => Self::Empty,
            Self::Node(value, rest) if value == target => rest.as_ref().clone(),
            Self::Node(value, rest) => {
                Self::Node(value.clone(), Box::new(rest.remove(target)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::List;

    fn sample() -> List<i32> {
        List::new().insert(30).insert(20).insert(10)
    }

    #[test]
    fn empty_list_has_no_head_or_tail() {
        let list: List<i32> = List::new();
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert_eq!(list.head(), None);
        assert_eq!(list.tail(), None);
    }

    #[test]
    fn cons_builds_head_and_tail() {
        let list = List::cons(10, List::cons(20, List::new()));
        assert_eq!(list.head(), Some(&10));
        assert_eq!(list.tail().unwrap().to_vec(), vec![20]);
        assert_eq!(list.len(), 2);
        assert!(!list.is_empty());
    }

    #[test]
    fn inserting_preserves_old_version() {
        let original = sample();
        let updated = original.insert(5);
        assert_eq!(updated.to_vec(), vec![5, 10, 20, 30]);
        assert_eq!(original.to_vec(), vec![10, 20, 30]);
    }

    #[test]
    fn inserting_into_empty_creates_one_value() {
        let empty = List::new();
        let one = empty.insert(10);
        assert!(empty.is_empty());
        assert_eq!(one.to_vec(), vec![10]);
        assert!(one.tail().unwrap().is_empty());
    }

    #[test]
    fn removal_handles_head_middle_tail_and_missing() {
        let original = sample();
        assert_eq!(original.remove(&10).to_vec(), vec![20, 30]);
        assert_eq!(original.remove(&20).to_vec(), vec![10, 30]);
        assert_eq!(original.remove(&30).to_vec(), vec![10, 20]);
        assert_eq!(original.remove(&99).to_vec(), vec![10, 20, 30]);
        assert_eq!(original.to_vec(), vec![10, 20, 30]);
    }

    #[test]
    fn removal_handles_empty_and_single_element() {
        let empty: List<i32> = List::new();
        assert!(empty.remove(&10).is_empty());
        let single = empty.insert(10);
        assert!(single.remove(&10).is_empty());
        assert_eq!(single.remove(&20).to_vec(), vec![10]);
        assert_eq!(single.to_vec(), vec![10]);
    }

    #[test]
    fn removal_deletes_only_the_first_occurrence() {
        let original = List::new().insert(10).insert(20).insert(10);
        assert_eq!(original.remove(&10).to_vec(), vec![20, 10]);
        assert_eq!(original.to_vec(), vec![10, 20, 10]);
    }

    #[test]
    fn reversing_preserves_old_version_and_round_trips() {
        let original = sample();
        assert_eq!(original.reverse().to_vec(), vec![30, 20, 10]);
        assert_eq!(original.reverse().reverse(), original);
        assert_eq!(original.to_vec(), vec![10, 20, 30]);
    }

    #[test]
    fn reversing_empty_and_single_element_is_valid() {
        let empty: List<i32> = List::new();
        assert!(empty.reverse().is_empty());
        assert_eq!(empty.insert(10).reverse().to_vec(), vec![10]);
    }

    #[test]
    fn generic_list_works_with_owned_strings() {
        let list = List::new().insert(String::from("Rust")).insert(String::from("Hello"));
        assert_eq!(list.head().map(String::as_str), Some("Hello"));
        let removed = list.remove(&String::from("Hello"));
        assert_eq!(removed.to_vec(), vec![String::from("Rust")]);
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn maps_without_changing_the_original() {
        let original = sample();
        assert_eq!(original.map(|n| n * 2).to_vec(), vec![20, 40, 60]);
        assert_eq!(original.map(|n| n.to_string()).to_vec(), vec!["10", "20", "30"]);
        assert_eq!(original.to_vec(), vec![10, 20, 30]);
        let empty: List<i32> = List::new();
        assert!(empty.map(|n| n * 2).is_empty());
    }

    #[test]
    fn folds_with_a_base_and_a_combining_function() {
        let empty: List<i32> = List::new();
        assert_eq!(empty.fold_right(7, |n, total| n + total), 7);
        assert_eq!(sample().fold_right(0, |n, total| n + total), 60);
        let list = List::new().insert(4).insert(3).insert(2);
        assert_eq!(list.fold_right(1, |n, product| n * product), 24);
        // Shows the direction: 2 - (3 - (4 - 0)) = 3.
        assert_eq!(list.fold_right(0, |n, rest| n - rest), 3);
    }
}
