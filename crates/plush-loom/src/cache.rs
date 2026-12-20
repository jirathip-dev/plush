use std::collections::VecDeque;
use std::sync::Arc;

use plushspec::{Plush, PlushRigPose};

use crate::{Bake, BakeError, PlushMesh, bake_pose, posed};

/// Shared CPU meshes for a small set of recurring poses of one resolved figure at one detail level.
pub struct BakeCache {
    plush: Arc<Plush>,
    settings: Bake,
    capacity: usize,
    entries: VecDeque<(PlushRigPose, Arc<[PlushMesh]>)>,
}

impl BakeCache {
    /// Retains at most `capacity` poses in order of use. Zero disables retention.
    #[must_use]
    pub fn new(plush: impl Into<Arc<Plush>>, settings: Bake, capacity: usize) -> Self {
        Self {
            plush: plush.into(),
            settings,
            capacity,
            entries: VecDeque::new(),
        }
    }

    /// Shares an existing bake or bakes the entire pose before evicting the least recently used one.
    pub fn get_or_bake(&mut self, pose: &PlushRigPose) -> Result<Arc<[PlushMesh]>, BakeError> {
        let key = bake_pose(pose);
        if let Some(index) = self.entries.iter().position(|(p, _)| p == &key)
            && let Some(entry) = self.entries.remove(index)
        {
            let meshes = Arc::clone(&entry.1);
            self.entries.push_back(entry);
            return Ok(meshes);
        }
        let meshes: Arc<[PlushMesh]> = posed(&self.plush, &key, &self.settings)?.into();
        if self.capacity != 0 {
            if self.entries.len() == self.capacity {
                self.entries.pop_front();
            }
            self.entries.push_back((key, Arc::clone(&meshes)));
        }
        Ok(meshes)
    }

    /// Releases the cache's references. Previously returned meshes remain valid.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
