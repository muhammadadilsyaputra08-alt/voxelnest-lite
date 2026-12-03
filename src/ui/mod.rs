use bevy::prelude::*;
use crate::components::*;
use crate::resources::*;
use crate::systems::RecipeBook;

// Marker components for touch UI
#[derive(Component)]
pub struct VirtualJoystick;

#[derive(Component)]
pub struct ActionButtonDig;

#[derive(Component)]
pub struct ActionButtonPlace;

#[derive(Component)]
pub struct ActionButtonJump;

#[derive(Component)]
pub struct ActionButtonInv;

#[derive(Component)]
pub struct InventoryPanel;

#[derive(Component)]
pub struct CraftingPanel;

#[derive(Component)]
pub struct InventorySlotUi(pub usize);

pub fn setup_ui(mut commands: Commands) {
    // Root
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                ..default()
            },
            HudRoot,
        ))
        .with_children(|parent| {
            // Top: bars
            parent
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Percent(100.0),
                        height: Val::Px(40.0),
                        padding: UiRect::all(Val::Px(8.0)),
                        column_gap: Val::Px(10.0),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    ..default()
                })
                .with_children(|top| {
                    top.spawn(NodeBundle {
                        style: Style { width: Val::Px(130.0), height: Val::Px(14.0), ..default() },
                        background_color: Color::srgb(0.2, 0.1, 0.1).into(),
                        ..default()
                    })
                    .with_children(|bar| {
                        bar.spawn((
                            NodeBundle {
                                style: Style { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                                background_color: Color::srgb(0.85, 0.2, 0.2).into(),
                                ..default()
                            },
                            HealthBar,
                        ));
                    });

                    top.spawn(NodeBundle {
                        style: Style { width: Val::Px(130.0), height: Val::Px(14.0), ..default() },
                        background_color: Color::srgb(0.15, 0.12, 0.05).into(),
                        ..default()
                    })
                    .with_children(|bar| {
                        bar.spawn((
                            NodeBundle {
                                style: Style { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                                background_color: Color::srgb(0.9, 0.7, 0.15).into(),
                                ..default()
                            },
                            HungerBar,
                        ));
                    });
                });

            // Middle spacer + right-side action buttons (for touch)
            parent
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::FlexEnd,
                        padding: UiRect::all(Val::Px(16.0)),
                        ..default()
                    },
                    ..default()
                })
                .with_children(|mid| {
                    // Left: virtual joystick base
                    mid.spawn((
                        NodeBundle {
                            style: Style {
                                width: Val::Px(120.0),
                                height: Val::Px(120.0),
                                border: UiRect::all(Val::Px(3.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            background_color: Color::srgba(0.1, 0.1, 0.12, 0.45).into(),
                            border_color: Color::srgba(1.0, 1.0, 1.0, 0.35).into(),
                            ..default()
                        },
                        VirtualJoystick,
                    ))
                    .with_children(|joy| {
                        joy.spawn(NodeBundle {
                            style: Style {
                                width: Val::Px(48.0),
                                height: Val::Px(48.0),
                                border: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            background_color: Color::srgba(0.9, 0.9, 0.95, 0.55).into(),
                            border_color: Color::srgba(1.0, 1.0, 1.0, 0.6).into(),
                            ..default()
                        });
                    });

                    // Right: action buttons column
                    mid.spawn(NodeBundle {
                        style: Style {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(10.0),
                            ..default()
                        },
                        ..default()
                    })
                    .with_children(|btns| {
                        for (label, marker) in [
                            ("DIG", "dig"),
                            ("PLACE", "place"),
                            ("JUMP", "jump"),
                            ("INV", "inv"),
                        ] {
                            let mut entity = btns.spawn(NodeBundle {
                                style: Style {
                                    width: Val::Px(64.0),
                                    height: Val::Px(64.0),
                                    border: UiRect::all(Val::Px(2.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                background_color: Color::srgba(0.15, 0.18, 0.22, 0.7).into(),
                                border_color: Color::srgba(0.7, 0.75, 0.8, 0.6).into(),
                                ..default()
                            });
                            match marker {
                                "dig" => { entity.insert(ActionButtonDig); }
                                "place" => { entity.insert(ActionButtonPlace); }
                                "jump" => { entity.insert(ActionButtonJump); }
                                "inv" => { entity.insert(ActionButtonInv); }
                                _ => {}
                            }
                            entity.with_children(|b| {
                                b.spawn(TextBundle::from_section(
                                    label,
                                    TextStyle {
                                        font_size: 13.0,
                                        color: Color::WHITE,
                                        ..default()
                                    },
                                ));
                            });
                        }
                    });
                });

            // Bottom hotbar
            parent
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Percent(100.0),
                        height: Val::Px(60.0),
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(4.0),
                        padding: UiRect::all(Val::Px(6.0)),
                        ..default()
                    },
                    background_color: Color::srgba(0.0, 0.0, 0.0, 0.4).into(),
                    ..default()
                })
                .with_children(|hotbar| {
                    for i in 0..9 {
                        hotbar
                            .spawn((
                                NodeBundle {
                                    style: Style {
                                        width: Val::Px(50.0),
                                        height: Val::Px(50.0),
                                        border: UiRect::all(Val::Px(2.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    background_color: Color::srgba(0.12, 0.12, 0.15, 0.85).into(),
                                    border_color: Color::srgb(0.4, 0.4, 0.45).into(),
                                    ..default()
                                },
                                HotbarSlot(i),
                            ))
                            .with_children(|slot| {
                                slot.spawn(TextBundle::from_section(
                                    format!("{}", i + 1),
                                    TextStyle {
                                        font_size: 12.0,
                                        color: Color::srgba(1.0, 1.0, 1.0, 0.45),
                                        ..default()
                                    },
                                ));
                            });
                    }
                });
        });

    // Crosshair
    commands.spawn((
        NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: Val::Px(16.0),
                height: Val::Px(16.0),
                margin: UiRect::new(Val::Px(-8.0), Val::Px(0.0), Val::Px(-8.0), Val::Px(0.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            border_color: Color::WHITE.into(),
            background_color: Color::NONE.into(),
            ..default()
        },
        Crosshair,
    ));

    // Inventory panel (hidden by default)
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.0),
                    top: Val::Percent(50.0),
                    width: Val::Px(320.0),
                    height: Val::Px(280.0),
                    margin: UiRect::new(Val::Px(-160.0), Val::Px(0.0), Val::Px(-140.0), Val::Px(0.0)),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(12.0)),
                    row_gap: Val::Px(8.0),
                    display: Display::None,
                    ..default()
                },
                background_color: Color::srgba(0.08, 0.09, 0.12, 0.92).into(),
                border_color: Color::srgb(0.5, 0.55, 0.6).into(),
                ..default()
            },
            InventoryPanel,
        ))
        .with_children(|panel| {
            panel.spawn(TextBundle::from_section(
                "Inventory  |  R = craft first available",
                TextStyle { font_size: 16.0, color: Color::WHITE, ..default() },
            ));
            // 4 rows x 9 slots visual
            for row in 0..4 {
                panel
                    .spawn(NodeBundle {
                        style: Style {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(4.0),
                            ..default()
                        },
                        ..default()
                    })
                    .with_children(|row_node| {
                        for col in 0..9 {
                            let idx = row * 9 + col;
                            row_node.spawn((
                                NodeBundle {
                                    style: Style {
                                        width: Val::Px(32.0),
                                        height: Val::Px(32.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    background_color: Color::srgba(0.15, 0.15, 0.18, 0.9).into(),
                                    border_color: Color::srgb(0.35, 0.35, 0.4).into(),
                                    ..default()
                                },
                                InventorySlotUi(idx),
                            ))
                            .with_children(|cell| {
                                cell.spawn(TextBundle::from_section(
                                    "",
                                    TextStyle {
                                        font_size: 9.0,
                                        color: Color::srgba(1.0, 1.0, 1.0, 0.85),
                                        ..default()
                                    },
                                ));
                            });
                        }
                    });
            }
        });
}

pub fn update_hud(
    stats: Res<PlayerStats>,
    inventory: Res<Inventory>,
    mut health_q: Query<&mut Style, (With<HealthBar>, Without<HungerBar>)>,
    mut hunger_q: Query<&mut Style, (With<HungerBar>, Without<HealthBar>)>,
    mut slots: Query<(&HotbarSlot, &mut BorderColor)>,
    mut inv_labels: Query<(&InventorySlotUi, &Children)>,
    mut texts: Query<&mut Text>,
) {
    if let Ok(mut style) = health_q.get_single_mut() {
        style.width = Val::Percent((stats.health / stats.max_health * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut style) = hunger_q.get_single_mut() {
        style.width = Val::Percent((stats.hunger / stats.max_hunger * 100.0).clamp(0.0, 100.0));
    }
    for (slot, mut border) in slots.iter_mut() {
        *border = if slot.0 == stats.selected_slot {
            Color::srgb(0.95, 0.85, 0.3).into()
        } else {
            Color::srgb(0.4, 0.4, 0.45).into()
        };
    }
    // Inventory panel labels
    for (slot_ui, children) in inv_labels.iter_mut() {
        let label = if let Some(Some(s)) = inventory.slots.get(slot_ui.0) {
            let short = s.item_name.replace("_item", "").chars().take(4).collect::<String>();
            format!("{}×{}", short, s.count)
        } else {
            String::new()
        };
        for child in children.iter() {
            if let Ok(mut text) = texts.get_mut(*child) {
                text.sections[0].value = label.clone();
            }
        }
    }
}

/// Toggle inventory panel with E or INV button; map touch buttons to actions.
pub fn ui_button_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut touch_state: ResMut<TouchInputState>,
    mut panel_q: Query<&mut Style, With<InventoryPanel>>,
    mut inv_open: Local<bool>,
) {
    // Keyboard toggle
    if keyboard.just_pressed(KeyCode::KeyE) {
        *inv_open = !*inv_open;
    }

    // Apply visibility
    if let Ok(mut style) = panel_q.get_single_mut() {
        style.display = if *inv_open {
            Display::Flex
        } else {
            Display::None
        };
    }

    // Touch action buttons are handled via screen zones in input system;
    // here we only manage panel state.
    let _ = &touch_state;
}
