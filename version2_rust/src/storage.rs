// storage.rs

//! Modulo Storage
use crate::task::Task;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// Tipo alias compartido para almacenamiento en la aplicacion, representa el registro global
#[allow(dead_code)]
pub type Storage = Arc<Mutex<HashMap<String, Task>>>;
