// HashSet
// HashSet is a set of unique values of type T. Adding and removing values is fast, and it is fast to ask whether a given value is in the set or not. The HashSet structure is defined in the std::collections module. This module should be explicitly imported to access the HashSet structure.
//
// Syntax: Creating a HashSet
// let mut hash_set_name = HashSet::new();
// The static method, new, of HashSet structure is used to create a HashSet. This method creates an empty HashSet.
//
// The following table lists some of the commonly used methods of the HashSet structure.
//
// Sr.No	Method	Signature & Description
// 1	insert()
// pub fn insert(&mut self, value: T) -> bool
//
// Adds a value to the set. If the set did not have this value present, true is returned else false.
//
// 2	len()
// pub fn len(&self) -> usize
//
// Returns the number of elements in the set.
//
// 3	get()
// pub fn get<Q:?Sized>(&self, value: &Q) -> Option<&T> where T: Borrow,Q: Hash + Eq,
//
// Returns a reference to the value in the set, if any that is equal to the given value.
//
// 4	iter()
// pub fn iter(&self) -> Iter
//
// Returns an iterator visiting all elements in arbitrary order. The iterator element type is &'a T.
//
// 5	contains_key
// pub fn contains<Q: ?Sized>(&self, value: &Q) -> bool
//
// Returns true if the set contains a value.
//
// 6	remove()
// pub fn remove<Q: ?Sized>(&mut self, value: &Q) -> bool
//
// Removes a value from the set. Returns true if the value was present in the set.