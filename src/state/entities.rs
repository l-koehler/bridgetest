use azalea::core::entity_id::MinecraftEntityId;
use bevy_ecs::component::Component;
use bimap::BiMap;
use std::collections::HashMap;

#[derive(Clone)]
pub struct EntityState {
    // 32 bit server-side ID <-> 16 bit client-side ID
    pub entity_id_map: BiMap<MinecraftEntityId, u16>,
    // allocatable (free) ID ranges on the client
    // adjacent free ranges are joined on entity removal, range is inclusive on both sides
    // adding a entity will pick the lowest ID of the smallest range to prevent fragmentation
    // starts with 0 and 1 non-allocatable, 0 is invalid and 1 is used by the player (it has no server-side ID)
    pub c_alloc_id_ranges: Vec<(u16, u16)>,
    // entities that will be updated in the next tick
    // used to prevent flooding the client with thousands of packets
    // side effect: we only iterate the ECS once
    pub entities_update_scheduled: Vec<MinecraftEntityId>,
    // entities whose MC metadata changed and may need a model/texture re-check
    // (e.g. a variant becoming known, or a baby growing up), processed next tick
    pub appearance_update_scheduled: Vec<MinecraftEntityId>,
    // (mesh, textures, size) last actually sent to the client, so the tick
    // loop only resends AOCSetProperties when the resolved appearance actually changed
    pub entity_appearance: HashMap<MinecraftEntityId, (String, Vec<String>, [f32; 3])>,
}

impl Default for EntityState {
    fn default() -> Self {
        EntityState {
            entity_id_map: BiMap::new(),
            c_alloc_id_ranges: vec![(2, u16::MAX)], // 0 is invalid, 1 is the player (PLAYER_CLIENT_ID)
            entities_update_scheduled: Vec::new(),
            appearance_update_scheduled: Vec::new(),
            entity_appearance: HashMap::new(),
        }
    }
}

// Azalea doesn't store head rotation in the ECS by itself for some reason
// we do get pitch in the ECS (one field: body for non-swiveling entities, otherwise head pitch)
#[derive(Component, Clone, Copy, Debug)]
pub struct HeadYaw(pub f32);
