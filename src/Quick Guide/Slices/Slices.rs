// - Slices
// A slice is a pointer to a block of memory. Slices can be used to access portions of data stored in contiguous memory blocks. It can be used with data structures like arrays, vectors and strings. Slices use index numbers to access portions of data. The size of a slice is determined at runtime.
//
// Slices are pointers to the actual data. They are passed by reference to functions, which is also known as borrowing.
//
// For example, slices can be used to fetch a portion of a string value. A sliced string is a pointer to the actual string object. Therefore, we need to specify the starting and ending index of a String. Index starts from 0 just like arrays.
//
// Syntax
// let sliced_value = &data_structure[start_index..end_index]
// The minimum index value is 0 and the maximum index value is the size of the data structure. NOTE that the end_index will not be included in final string.
//
// The diagram below shows a sample string Tutorials, that has 9 characters. The index of the first character is 0 and that of the last character is 8.
//
