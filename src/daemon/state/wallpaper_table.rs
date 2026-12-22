use std::{
    cell::Ref,
    collections::{HashMap, HashSet},
    fmt::{self, Write},
    fs::{self, File, Metadata},
    hash::Hash,
    ops::{Deref, DerefMut},
    path::Path,
    rc::Rc,
};

use phf::{Set, phf_set};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{SeqAccess, Visitor},
};
use walkdir::WalkDir;

use crate::{core::Warning, daemon::{config::Config, media_info::MediaType}};
use super::{SharedWallpaperNode, Wallpaper, WallpaperNode};

type Table = HashMap<Rc<Path>, Wallpaper>;

#[derive(Debug, Clone)]
pub struct WallpaperTable(Table);

impl From<Table> for WallpaperTable {
    fn from(table: Table) -> Self {
        Self(table)
    }
}

impl Deref for WallpaperTable {
    type Target = Table;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for WallpaperTable {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Serialize for WallpaperTable {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(self.values())
    }
}

impl<'de> Deserialize<'de> for WallpaperTable {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct TableVisitor;

        impl<'de> Visitor<'de> for TableVisitor {
            type Value = WallpaperTable;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a sequence of items")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut map = HashMap::with_capacity(seq.size_hint().unwrap_or(0));

                while let Some(item) = seq.next_element::<Wallpaper>()? {
                    let key = Rc::clone(item.path());
                    map.insert(key, item);
                }

                Ok(WallpaperTable(map))
            }
        }

        deserializer.deserialize_seq(TableVisitor)
    }
}

impl WallpaperTable {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn get_or_insert(&mut self, path: impl AsRef<Path>) -> &mut Wallpaper {
        let path = path.as_ref();

        if !self.contains_key(path) {
            let path = Rc::<Path>::from(path);
            self.insert(path.clone(), Wallpaper::new(path));
        }

        self.get_mut(path).unwrap()
    }

    #[must_use]
    pub(crate) fn find_all_children<I, N>(&mut self, config: &Config, nodes: I, warning: &mut Warning) -> Vec<&mut Wallpaper>
    where
        I: IntoIterator<Item = N>,
        N: AsRef<SharedWallpaperNode>,
    {
        let mut paths = HashSet::new();

        for rc in nodes {
            let node = rc.as_ref().borrow();

            match fs::metadata(node.path()) {
                Ok(metadata) => self.add_all_children(config, node, metadata, &mut paths, warning),
                Err(err) => warning.append_msg_error_path("couldn't get file metadata", &err, node.path()),
            }
        }

        get_disjoint_mut_from_index_set(self, &paths)
    }

    fn add_all_children(&mut self, config: &Config, current_node: Ref<WallpaperNode>, metadata: Metadata, paths: &mut HashSet<Rc<Path>>, warning: &mut Warning) {
        let current_path = current_node.path();
        let matcher = config.media_type_matcher();

        if metadata.is_file() && ext_matches(current_path) && check_accessible(current_path, warning) {
            let wallpaper = self.get_or_insert(current_path);
            let media_type = wallpaper.get_or_update_media_type();

            if media_type.as_ref().is_some_and(|typ| matcher(*typ)) {
                paths.insert(Rc::clone(wallpaper.path()));
            } else {
                let media_type_str = match media_type {
                    Some(MediaType::Image) => "image",
                    Some(MediaType::Video) => "video",
                    None => "file with unknown type",
                };

                let _ = writeln!(warning, "Warning: couldn't find command for {}: '{}'", media_type_str, current_path.display());
            }

            return;
        }

        if metadata.is_dir() {
            let walk_dir = WalkDir::new(current_path)
                .follow_links(true)
                .same_file_system(false)
                .max_depth(current_node.recursive_level.get().into());

            for entry in walk_dir {
                match entry {
                    Ok(dir_entry) => {
                        let path = dir_entry.path();

                        if dir_entry.file_type().is_file() && ext_matches(path) && check_accessible(path, warning) {
                            let wallpaper = self.get_or_insert(path);

                            if wallpaper.get_or_update_media_type().is_some_and(&matcher) {
                                paths.insert(Rc::clone(wallpaper.path()));
                            }
                        }
                    }

                    Err(err) => {
                        if err.io_error().is_some() {
                            warning.append_msg_error_path("I/O error", &err, current_node.path());
                        } else {
                            warning.append_msg_error("Walkdir error", &err);
                        }
                    }
                }
            }

            return;
        }
    }
}

static EXTENSIONS: Set<&str> = phf_set! {
    "jpg", "jpeg", "png", "apng", "webp", "gif", "bmp", "tiff", "tif", "ico", "heic", "heif", "avif",
    "mp4", "m4v", "mkv", "avi", "mov", "webm", "flv", "wmv",
};

fn ext_matches(path: impl AsRef<Path>) -> bool {
    path.as_ref().extension().and_then(|ext| ext.to_str()).is_some_and(|ext| EXTENSIONS.contains(ext))
}

fn check_accessible(path: impl AsRef<Path>, warning: &mut Warning) -> bool {
    let path = path.as_ref();

    match File::open(path) {
        Ok(_) => true,

        Err(err) => {
            let path = path.to_str().unwrap_or_default();
            warning.append_msg_error_path("couldn't open file", &err, path);
            false
        }
    }
}

pub fn get_disjoint_mut_from_index_set<'a, K, V>(map: &'a mut HashMap<K, V>, keys: &HashSet<K>) -> Vec<&'a mut V>
where
    K: Eq + Hash,
{
    let mut res = Vec::with_capacity(keys.len());

    for key in keys {
        if let Some(val) = map.get_mut(key) {
            // SAFETY:
            // 1. `keys` - это HashSet, поэтому все ключи в цикле гарантированно уникальны.
            // 2. Мы не меняем саму `map`, поэтому реаллокации бакетов HashMap не происходит, и указатели остаются валидными.
            // 3. Все полученные &mut V живут не больше, чем `map` (лайфтайм 'a).
            let ptr: *mut V = val;
            unsafe {
                res.push(&mut *ptr);
            }
        }
    }

    res
}
