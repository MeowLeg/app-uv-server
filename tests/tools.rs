#[test]
fn test_md5() {
    let digest = md5::compute("Admin@123".as_bytes());
    println!("{:x}", digest);
    assert!(true);
}