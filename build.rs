// Biên dịch lại khi thư mục migrations thay đổi, vì `sqlx::migrate!` nhúng chúng vào binary.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
