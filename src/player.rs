use rand::random;
use rapier2d::prelude::{Collider, ColliderBuilder, ColliderHandle, RigidBodyBuilder, RigidBodyHandle};
use serde::{Deserialize, Serialize};

use crate::space::Space;

pub struct Player {
    id: PlayerId,
    rigid_body_handle: RigidBodyHandle,
    collider_handle: ColliderHandle
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct PlayerId {
    id: u32
}

impl Player {
    pub fn new(
        position: glamx::Pose2,
        space: &mut Space
    ) -> Self {

        let rigid_body_handle = space.rigid_body_set.insert(
            RigidBodyBuilder::dynamic()
                .pose(position)
        );

        let collider_handle = space.collider_set.insert_with_parent(
            ColliderBuilder::cuboid(20., 20.), 
            rigid_body_handle, 
            &mut space.rigid_body_set
        );
        Self {
            id: PlayerId::new(),
            rigid_body_handle: rigid_body_handle,
            collider_handle: collider_handle,
        }
    }
}

impl PlayerId {
    pub fn new() -> Self {
        Self {
            id: random(),
        }
    }
}