// تعریف یک ثابت (معمولاً با حروف بزرگ و زیرخط)
// در تعریف یک const حتما بایستی نوع Type مشخص شود
const SECONDS_IN_MINUTE: u32 = 60;
const PI: f32 = 3.14;
const MAX_BLOCK_SIZE: usize = 1_000_000;
fn main() {
    println!("Seconds in a minute: {}", SECONDS_IN_MINUTE);
    println!("PI Number: {}", PI);
    println!("MAX_BLOCK_SIZE: {}", MAX_BLOCK_SIZE);
}
