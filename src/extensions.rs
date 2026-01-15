use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Clone, PartialEq, Debug)]
pub enum Permission {
    DomAccess,
    ScriptInjection,
    StorageAccess,
    NetworkAccess,
}

#[derive(Hash, Eq, PartialEq, Clone, Debug)]
pub enum HookType {
    PageLoad,
    DomReady,
    ScriptInjection,
}

pub struct Extension {
    pub name: String,
    pub version: String,
    pub permissions: Vec<Permission>,
    pub hooks: HashMap<HookType, Box<dyn Fn() + Send + Sync>>,
}

pub struct ExtensionsManager {
    extensions: Vec<Extension>,
}

impl ExtensionsManager {
    pub fn new() -> Self {
        ExtensionsManager {
            extensions: Vec::new(),
        }
    }

    pub fn load_from_directory(&mut self, path: &Path) -> std::io::Result<()> {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let name = entry.file_name().to_string_lossy().into_owned();
                // Basic implementation: assume default version and no hooks/permissions
                // In a full implementation, load from manifest files in the directory
                let version = "1.0".to_string();
                let permissions = Vec::new();
                let hooks = HashMap::new();
                self.extensions.push(Extension {
                    name,
                    version,
                    permissions,
                    hooks,
                });
            }
        }
        Ok(())
    }

    pub fn register_extension(&mut self, ext: Extension) {
        self.extensions.push(ext);
    }

    pub fn execute_hook(&self, hook: HookType) {
        for ext in &self.extensions {
            if let Some(hook_fn) = ext.hooks.get(&hook) {
                hook_fn();
            }
        }
    }

    pub fn check_permissions(&self, ext: &Extension, perm: Permission) -> bool {
        ext.permissions.contains(&perm)
    }

    pub fn get_extensions(&self) -> &[Extension] {
        &self.extensions
    }
}
