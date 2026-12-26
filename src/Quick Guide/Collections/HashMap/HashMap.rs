// HashMap
// A map is a collection of key-value pairs (called entries). No two entries in a map can have the same key. In short, a map is a lookup table. A HashMap stores the keys and values in a hash table. The entries are stored in an arbitrary order. The key is used to search for values in the HashMap. The HashMap structure is defined in the std::collections module. This module should be explicitly imported to access the HashMap structure.
//
// Syntax: Creating a HashMap
// let mut instance_name = HashMap::new();
// The static method new() of the HashMap structure is used to create a HashMap object. This method creates an empty HashMap.
//
// The commonly used functions of HashMap are discussed below −
//
// Sr.No	Method	Signature & Description
// 1	insert()
// pub fn insert(&mut self, k: K, v: V) -> Option
//
// Inserts a key/value pair, if no key then None is returned. After update, old value is returned.
//
// 2	len()
// pub fn len(&self) -> usize
//
// Returns the number of elements in the map.
//
// 3	get()
// pub fn get<Q: ?Sized>(&lself, k: &Q) -> Option<&V> where K:Borrow Q:Hash+ Eq
//
// Returns a reference to the value corresponding to the key.
//
// 4	iter()
// pub fn iter(&self) -> Iter<K, V>
//
// An iterator visiting all key-value pairs in arbitrary order. The iterator element type is (&'a K, &'a V).
//
// 5	contains_key
// pub fn contains_key<Q: ?Sized>(&self, k: &Q) -> bool
//
// Returns true if the map contains a value for the specified key.
//
// 6	remove()
// pub fn remove_entry<Q: ?Sized>(&mut self, k: &Q) -> Option<(K, V)>
//
// Removes a key from the map, returning the stored key and value if the key was previously in the map.