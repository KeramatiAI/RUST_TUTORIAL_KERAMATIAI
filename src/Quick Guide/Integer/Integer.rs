// Integer
// An integer is a number without a fractional component. Simply put, the integer data type is used to represent whole numbers.
//
// Integers can be further classified as Signed and Unsigned. Signed integers can store both negative and positive values. Unsigned integers can only store positive values. A detailed description if integer types is given below −
//
// Sr.No.	Size	Signed	Unsigned
// 1	8 bit	i8	u8
// 2	16 bit	i16	u16
// 3	32 bit	i32	u32
// 4	64 bit	i64	u64
// 5	128 bit	i128	u128
// 6	Arch	isize	usize
// The size of an integer can be arch. This means the size of the data type will be derived from the architecture of the machine. An integer the size of which is arch will be 32 bits on an x86 machine and 64 bits on an x64 machine. An arch integer is primarily used when indexing some sort of collection.