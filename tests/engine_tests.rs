use kvdb::StorageEngine;

#[test]
fn new_engine_is_empty() {
    let engine = StorageEngine::new();
    assert!(engine.is_empty());
    assert_eq!(engine.len(), 0);
}

#[test]
fn set_and_get() {
    let mut engine = StorageEngine::new();
    engine.set(b"key".to_vec(), b"value".to_vec());
    let result = engine.get(b"key");

    assert!(!engine.is_empty());
    assert_eq!(result, Some(b"value".as_slice()));
}

#[test]
fn get_nonexistent_key() {
    let engine = StorageEngine::new();
    let result = engine.get(b"key");

    assert_eq!(result, None);
}

#[test]
fn override_existing_key() {
    let mut engine = StorageEngine::new();
    engine.set(b"key1".to_vec(), b"value1".to_vec());
    engine.set(b"key1".to_vec(), b"value2".to_vec());
    let result = engine.get(b"key1");

    assert_eq!(result, Some(b"value2".as_slice()));
    assert_eq!(engine.len(), 1);
}

#[test]
fn delete_existing_key() {
    let mut engine = StorageEngine::new();
    engine.set(b"key1".to_vec(), b"value1".to_vec());
    let result = engine.delete(b"key1");
    let get_result = engine.get(b"key1");

    assert!(result);
    assert_eq!(get_result, None);
    assert!(engine.is_empty());
}

#[test]
fn delete_nonexisting_key() {
    let mut engine = StorageEngine::new();
    engine.set(b"key1".to_vec(), b"value1".to_vec());
    let result = engine.delete(b"key2");

    assert!(!result);
    assert_eq!(engine.get(b"key1"), Some(b"value1".as_slice()));
}

#[test]
fn contains_key() {
    let mut engine = StorageEngine::new();
    engine.set(b"key1".to_vec(), b"value1".to_vec());
    let result = engine.contains(b"key1");
    let false_result = engine.contains(b"key2");

    assert!(result);
    assert!(!false_result);

    engine.delete(b"key1");

    assert!(!engine.contains(b"key1"));
}

#[test]
fn len_tracks_entries() {
    let mut engine = StorageEngine::new();
    engine.set(b"key1".to_vec(), b"value1".to_vec());
    engine.set(b"key2".to_vec(), b"value2".to_vec());
    engine.set(b"key3".to_vec(), b"value3".to_vec());

    assert_eq!(engine.len(), 3);
    assert!(!engine.is_empty());

    engine.delete(b"key1");

    assert_eq!(engine.len(), 2);

    engine.delete(b"key2");
    engine.delete(b"key3");

    assert_eq!(engine.len(), 0);
    assert!(engine.is_empty());
}

#[test]
fn store_empty_value() {
    let mut engine = StorageEngine::new();
    engine.set(b"key1".to_vec(), Vec::new());

    assert_eq!(engine.get(b"key1"), Some([].as_slice()));
    assert!(engine.contains(b"key1"));
    assert_eq!(engine.len(), 1);
}

#[test]
fn store_binary_data() {
    let mut engine = StorageEngine::new();
    let key = vec![0x00, 0xFF];
    let value = vec![0xFF, 0x00, 0xAB, 0xCD];
    engine.set(key.clone(), value.clone());

    assert_eq!(engine.get(&key), Some(value.as_slice()));
}
