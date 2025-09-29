use sled::Db; pub fn store_fact(key: &str, value: &str) -> 
Result<(), Box<dyn std::error::Error>> {
    let db: Db = sled::open("seleste_memory")?; db.insert(key, 
    value.as_bytes())?; db.flush()?; Ok(())
}
pub fn recall_fact(key: &str) -> Option<String> { let db = 
    sled::open("seleste_memory").ok()?; 
    db.get(key).ok().flatten().map(|v| 
    String::from_utf8_lossy(&v).to_string())
}
