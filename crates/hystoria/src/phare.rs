use crate::stockage::{ConfigPath, Fichiers};
use crate::{clans, logique, metiers, personnage, royaumes};
use mod_api::{PlayerRef, ServerHost};
use serde::Deserialize;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;













