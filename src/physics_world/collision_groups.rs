use rapier2d::geometry::{InteractionGroups, InteractionTestMode};

pub mod collision_groups {
    use rapier2d::geometry::Group;

    pub const PLAYER: Group        = Group::GROUP_1;
    pub const PLATFORM: Group      = Group::GROUP_2;
}

pub fn player_groups() -> InteractionGroups {
    InteractionGroups::new(
        collision_groups::PLAYER,
        collision_groups::PLATFORM,
        InteractionTestMode::And,
    )
}

pub fn platform_groups() -> InteractionGroups {
    InteractionGroups::new(
        collision_groups::PLATFORM,
        collision_groups::PLAYER,
        InteractionTestMode::And,
    )
}
