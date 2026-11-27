//! File-backed task store.

use std::fmt;

use dcn_base::constants::MAX_MESSAGE_SIZE;
use dcn_base::measures::ByteLength;
use dcn_runtime::fs::FsRoot;
use dcn_runtime::fs::FileSystemError;

use crate::error::PersistenceError;
use crate::record::PersistedNetworkState;
use crate::record::PersistedTask;

/// A directory-backed store for tasks and the network snapshot.
pub struct TaskStore {
    pub root: FsRoot,
    pub directory: String,
}

impl TaskStore {
    pub fn new(directory: &str) -> TaskStore {
        TaskStore {
            root: FsRoot::at(directory),
            directory: String::from(directory),
        }
    }

    pub fn at_root(root: FsRoot, directory: &str) -> TaskStore {
        TaskStore {
            root,
            directory: String::from(directory),
        }
    }

    pub fn root(&self) -> &FsRoot {
        &self.root
    }

    pub fn ensure_directory(&self) -> std::result::Result<(), PersistenceError> {
        self.root
            .make_directory("")
            .map_err(PersistenceError::from)?;
        Ok(())
    }

    fn task_file_name(task_id: &str) -> String {
        let mut name = String::from("task_");
        name.push_str(task_id);
        name.push_str(".json");
        name
    }

    pub fn task_path(&self, task_id: &str) -> String {
        let mut path = self.directory.clone();
        path.push('/');
        path.push_str(TaskStore::task_file_name(task_id).as_str());
        path
    }

    pub fn persist_task(
        &self,
        task: &dcn_model::task::ComputeTask,
    ) -> std::result::Result<(), PersistenceError> {
        let record = PersistedTask::from_task(task);
        let text = record.to_json_text();
        let path = TaskStore::task_file_name(task.id.as_text().as_str());
        self.root.write_text(path.as_str(), text.as_str())?;
        Ok(())
    }

    pub fn load_task(
        &self,
        task_id: &str,
    ) -> std::result::Result<Option<dcn_model::task::ComputeTask>, PersistenceError> {
        let path = TaskStore::task_file_name(task_id);
        let text = match self.root.read_text(path.as_str(), ByteLength::from_usize(MAX_MESSAGE_SIZE)) {
            Ok(text) => text,
            Err(FileSystemError::NotFound { .. }) => return Ok(None),
            Err(error) => return Err(PersistenceError::from(error)),
        };
        let record = PersistedTask::from_json_text(text.as_str())?;
        Ok(Some(record.to_task()))
    }

    pub fn load_all_tasks(
        &self,
    ) -> std::result::Result<Vec<dcn_model::task::ComputeTask>, PersistenceError> {
        let listing = self.root.list_directory("")?;
        let mut tasks = Vec::new();
        for entry in listing.iter() {
            let name = entry.name.as_text();
            let name = name.as_ref();
            if !name.starts_with("task_") || !name.ends_with(".json") {
                continue;
            }
            let task_id = &name[5..name.len() - 5];
            if task_id.is_empty() {
                continue;
            }
            if let Some(task) = self.load_task(task_id)? {
                tasks.push(task);
            }
        }
        tasks.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(tasks)
    }

    pub fn delete_task(&self, task_id: &str) -> std::result::Result<(), PersistenceError> {
        let path = TaskStore::task_file_name(task_id);
        match self.root.delete_file(path.as_str()) {
            Ok(()) => Ok(()),
            Err(FileSystemError::NotFound { .. }) => Ok(()),
            Err(error) => Err(PersistenceError::from(error)),
        }
    }

    pub fn persist_network_state(
        &self,
        state: &PersistedNetworkState,
    ) -> std::result::Result<(), PersistenceError> {
        let text = dcn_codec::json::JsonWriter::compact(&state.to_json_value());
        self.root
            .write_text("network_state.json", text.as_str())?;
        Ok(())
    }

    pub fn load_network_state(
        &self,
    ) -> std::result::Result<Option<PersistedNetworkState>, PersistenceError> {
        let text = match self.root.read_text("network_state.json", ByteLength::from_usize(MAX_MESSAGE_SIZE)) {
            Ok(text) => text,
            Err(FileSystemError::NotFound { .. }) => return Ok(None),
            Err(error) => return Err(PersistenceError::from(error)),
        };
        let value = dcn_codec::json::JsonParser::parse(text.as_str())?;
        Ok(Some(PersistedNetworkState::from_json_value(&value)?))
    }
}

impl fmt::Debug for TaskStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TaskStore")
            .field("directory", &self.directory)
            .finish()
    }
}

impl Clone for TaskStore {
    fn clone(&self) -> Self {
        TaskStore {
            root: self.root.clone(),
            directory: self.directory.clone(),
        }
    }
}

impl PartialEq for TaskStore {
    fn eq(&self, other: &Self) -> bool {
        self.directory == other.directory
    }
}

impl Eq for TaskStore {}

impl std::hash::Hash for TaskStore {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.directory.hash(state);
    }
}

impl Default for TaskStore {
    fn default() -> Self {
        TaskStore::new("persist")
    }
}
