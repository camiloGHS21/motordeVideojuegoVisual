use super::hierarchy::hierarchy_ui;
use super::inspector::inspector_ui;
use super::nodes::nodes_ui;
use super::persistence::{LoadSceneRequest, SaveSceneRequest};
use super::theme::configure_theme;
use super::EditorState;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiUserTextures};
use bevy_rapier2d::prelude as rapier2d;
use bevy_rapier3d::prelude::*;

#[derive(SystemParam)]
pub struct EditorResources<'w> {
    pub editor_state: ResMut<'w, EditorState>,
    pub node_graph: ResMut<'w, super::nodes::NodeGraph>,
    pub console_logs: ResMut<'w, super::console::ConsoleLogs>,
    pub save_events: EventWriter<'w, SaveSceneRequest>,
    pub load_events: EventWriter<'w, LoadSceneRequest>,
    pub game_control: ResMut<'w, super::GameControl>,
    pub sprite_editor_state: ResMut<'w, super::sprite_editor::SpriteEditorState>,
    pub voxel_editor_state: ResMut<'w, super::voxel_editor::VoxelEditorState>,
    pub textures: ResMut<'w, Assets<Image>>,
    pub console_state: ResMut<'w, super::console::ConsoleState>,
    pub asset_server: Res<'w, AssetServer>,
    pub animation_editor_state: ResMut<'w, super::animation::AnimationEditorState>,
    pub prefab_registry: ResMut<'w, super::prefabs::PrefabRegistry>,
    pub script_registry: ResMut<'w, super::ScriptRegistry>,
    pub terrain_tools: ResMut<'w, super::terrain::TerrainTools>,
    pub scenes: Res<'w, Assets<Scene>>,
    pub spritesheet_state: ResMut<'w, super::spritesheet::SpritesheetEditorState>,
    pub skeleton_state: ResMut<'w, super::skeleton::SkeletonEditorState>,
    pub export_state: ResMut<'w, super::export::ExportState>,
    pub animator_state: ResMut<'w, super::animator::AnimatorEditorState>,
    pub spritesheet_loader_state: ResMut<'w, super::sprite2d::SpritesheetLoaderState>,
    pub tilemap_state: ResMut<'w, super::tilemap::TilemapEditorState>,
    pub tileset_registry: Res<'w, super::tilemap::TilesetRegistry>,
    pub sorting_layers: Res<'w, crate::editor::sorting_layers::SortingLayers>,
    pub ui_editor_state: ResMut<'w, super::ui_editor::UIEditorState>,

    pub game_systems_state: ResMut<'w, super::game_systems_ui::GameSystemsUIState>,
    pub tag_registry: Res<'w, super::scene_metadata::TagRegistry>,
    pub layer_registry: Res<'w, super::scene_metadata::LayerRegistry>,
    pub template_manager: ResMut<'w, super::templates::TemplateManager>,
}

pub fn editor_ui_system(
    mut contexts: EguiContexts,
    mut resources: EditorResources,
    hierarchy_query: Query<(
        Entity,
        Option<&Name>,
        Option<&Children>,
        Option<&Parent>,
        Option<&super::EditorMode3D>,
        Option<&super::EditorMode2D>,
    )>,
    mut queries: ParamSet<(
        Query<(
            Option<&Name>,
            Option<&mut Transform>,
            Option<&mut PointLight>,
            Option<&Handle<StandardMaterial>>,
            Option<&RigidBody>,
            Option<&Collider>,
            Option<&mut Sprite>,
            Option<&Handle<Image>>,
            Option<&mut super::physics2d::RigidBody2D>,
            Option<&mut super::physics2d::Collider2D>,
            Option<&super::EntityScript>,
            Option<&mut super::terrain::Terrain>,
            Option<&mut super::sprite2d::SpriteRenderer>,
            Option<&mut super::animator::AnimatorController>,
            (
                Option<&mut super::tilemap::Tilemap>,
                Option<&mut super::camera::CameraSettings>,
                Option<&mut crate::game::ui_loader::UILoader>,
                Option<&mut crate::game::RaycastVisualizer>,
                Option<&mut crate::game::CameraFollow2D>,
                Option<&mut crate::game::ParallaxLayer>,
                Option<&mut super::scene_metadata::ObjectTag>,
                Option<&mut super::scene_metadata::ObjectLayer>,
                (
                    Option<&mut super::game_ui::UIButton>,
                    Option<&mut super::game_ui::UILabel>,
                    Option<&mut super::game_ui::UIPanel>,
                    Option<&mut super::game_ui::UIProgressBar>,
                    Option<&mut super::game_ui::UIImage>,
                    Option<&mut super::game_ui::UISlider>,
                    Option<&mut super::game_ui::UITextField>,
                    Option<&mut super::game_ui::UIToggle>,
                    Option<&mut super::game_ui::UIDropdown>,
                    Option<&mut super::game_ui::UIRect>,
                )
            ),
        )>,
        Query<(
            Entity,
            Option<&Name>,
            Option<&Transform>,
            Option<&Handle<Mesh>>,
            Option<&Handle<StandardMaterial>>,
            Option<&PointLight>,
            Option<&Children>,
            Option<&super::scene_metadata::ObjectTag>,
            Option<&super::scene_metadata::ObjectLayer>,
            Option<&super::model_loader::ModelLoader>,
            (
                Option<&super::game_ui::UIButton>,
                Option<&super::game_ui::UILabel>,
                Option<&super::game_ui::UIPanel>,
                Option<&super::game_ui::UIProgressBar>,
                Option<&super::game_ui::UIImage>,
                Option<&super::game_ui::UISlider>,
                Option<&super::game_ui::UITextField>,
                Option<&super::game_ui::UIToggle>,
                Option<&super::game_ui::UIDropdown>,
                Option<&super::game_ui::UIRect>,
            )
        )>,
        Query<
            &mut super::camera::CameraSettings,
            With<super::camera::EditorCamera>,
        >,
    )>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    terrain_query: Query<Entity, With<super::terrain::Terrain>>,
    mut spritesheet_animator_query: Query<&mut super::sprite2d::SpritesheetAnimator>,
    mut animation_player_query: Query<&mut super::animation::AnimationPlayer>,
    player_controller_2d_query: Query<&crate::game::PlayerController2D>,
    mut particle_emitter_query: Query<&mut super::particles::ParticleEmitter>,
    // Advanced components - wrapped in ParamSet to avoid exceeding Bevy's param limit
    mut advanced_q: ParamSet<(
        Query<&mut super::components::SphereCollider>,
        Query<&mut super::components::CapsuleCollider>,
        Query<&mut super::components::CharacterController>,
        Query<&mut super::components::CameraShake>,
        Query<&mut super::components::CameraZoom>,
        Query<&mut super::components::TrailRenderer>,
        Query<&mut super::components::AudioSourceComponent>,
    )>,
) {
    // Pre-register textures for UI Editor to avoid borrow conflicts
    let mut ui_texture_ids = std::collections::HashMap::new();
    if resources.editor_state.active_view == super::EditorView::UI {
        use super::ui_editor::UIBuilderElementType;
        for element in &resources.ui_editor_state.elements {
             if !element.image_path.is_empty() && (matches!(element.element_type, UIBuilderElementType::Image) || matches!(element.element_type, UIBuilderElementType::Icon) || matches!(element.element_type, UIBuilderElementType::ImageButton)) {
                 let handle = resources.asset_server.load(&element.image_path);
                 let tid = contexts.add_image(handle);
                 ui_texture_ids.insert(element.image_path.clone(), tid);
             }
        }
    }

    // Use try_ctx_mut to avoid panic if Egui context isn't ready yet
    if let Some(ctx) = contexts.try_ctx_mut() {
        configure_theme(ctx);

        // Top Bar (Tabs + Toolbar)
        top_bar(
            ctx,
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut resources.editor_state,
            &mut resources.save_events,
            &mut resources.load_events,
            &mut resources.game_control,
            &mut resources.sprite_editor_state,
            &mut resources.voxel_editor_state,
            &mut resources.terrain_tools,
            &terrain_query,
            &mut resources.spritesheet_state,
            &mut resources.skeleton_state,
            &mut resources.export_state,
            &mut resources.animator_state,
            &mut queries.p2(),
            &mut resources.ui_editor_state,
            &mut resources.game_systems_state,
        );

        // Left Panel: Hierarchy (hide when in UI view)
        if resources.editor_state.active_view != super::EditorView::UI {
            egui::SidePanel::left("left_panel")
                .resizable(true)
                .default_width(250.0)
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.heading("Jerarquía"); // Spanish for Hierarchy
                    ui.separator();
                    hierarchy_ui(
                        ui,
                        &mut resources.editor_state,
                        &hierarchy_query,
                        &queries.p1(),
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        &mut resources.prefab_registry,
                        &mut resources.script_registry,
                    );
                });
        }

        // Right Panel: Inspector (hide when in UI view)
        if resources.editor_state.active_view != super::EditorView::UI {
            egui::SidePanel::right("right_panel")
                .resizable(true)
                .default_width(300.0)
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.heading("Inspector");
                    ui.separator();
                    inspector_ui(
                        ui,
                        &mut resources.editor_state,
                        &mut queries.p0(),
                        &mut materials,
                        &mut meshes,
                        &mut resources.textures,
                        &mut commands,
                        &mut resources.script_registry,
                        &mut resources.terrain_tools,
                        &hierarchy_query,
                        &resources.asset_server,
                        &mut spritesheet_animator_query,
                        &mut resources.spritesheet_loader_state,
                        &mut animation_player_query,
                        &player_controller_2d_query,
                        &mut resources.tilemap_state,
                        &mut resources.animator_state,
                        &resources.sorting_layers,
                        &mut particle_emitter_query,
                        &resources.tag_registry,
                        &resources.layer_registry,
                    );
                    
                    // Draw advanced components inside Inspector scroll area using ParamSet
                    if let Some(selected) = resources.editor_state.selected_entity {
                        if let Ok(mut c) = advanced_q.p0().get_mut(selected) {
                            super::components::sphere_collider_inspector(ui, &mut c);
                        }
                        if let Ok(mut c) = advanced_q.p1().get_mut(selected) {
                            super::components::capsule_collider_inspector(ui, &mut c);
                        }
                        if let Ok(mut c) = advanced_q.p2().get_mut(selected) {
                            super::components::character_controller_inspector(ui, &mut c);
                        }
                        if let Ok(mut s) = advanced_q.p3().get_mut(selected) {
                            super::components::camera_shake_inspector(ui, &mut s);
                        }
                        if let Ok(mut z) = advanced_q.p4().get_mut(selected) {
                            super::components::camera_zoom_inspector(ui, &mut z);
                        }
                        if let Ok(mut t) = advanced_q.p5().get_mut(selected) {
                            super::components::trail_renderer_inspector(ui, &mut t);
                        }
                        if let Ok(mut a) = advanced_q.p6().get_mut(selected) {
                            super::components::audio_source_inspector(ui, &mut a);
                        }
                    }
                });
        }

        // Spritesheet Loader Modal
        super::sprite2d::spritesheet_loader_modal(
            ctx,
            &mut resources.spritesheet_loader_state,
            &mut resources.textures,
            &mut spritesheet_animator_query,
        );

        // Bottom Panel: Assets / Console (hide when in UI view)
        if resources.editor_state.active_view != super::EditorView::UI {
            egui::TopBottomPanel::bottom("bottom_panel")
                .resizable(true)
                .default_height(200.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(
                                resources.editor_state.active_bottom_tab == super::BottomTab::Assets,
                                "Assets",
                            )
                            .clicked()
                        {
                            resources.editor_state.active_bottom_tab = super::BottomTab::Assets;
                        }
                        if ui
                            .selectable_label(
                                resources.editor_state.active_bottom_tab == super::BottomTab::Console,
                                "Console",
                            )
                            .clicked()
                        {
                            resources.editor_state.active_bottom_tab = super::BottomTab::Console;
                        }
                        if ui
                            .selectable_label(
                                resources.editor_state.active_bottom_tab == super::BottomTab::Animation,
                                "🎬 Animation",
                            )
                            .clicked()
                        {
                            resources.editor_state.active_bottom_tab = super::BottomTab::Animation;
                        }
                    });
                    ui.separator();

                    match resources.editor_state.active_bottom_tab {
                        super::BottomTab::Assets => {
                            super::assets_panel::assets_panel_ui(
                                ui,
                                &mut resources.editor_state,
                                &mut resources.prefab_registry,
                                &resources.asset_server,
                                &resources.scenes,
                            );
                        }
                        super::BottomTab::Console => {
                            super::console::console_ui(
                                ui,
                                &mut resources.console_logs,
                                &mut resources.console_state,
                            );
                        }
                        super::BottomTab::Animation => {
                            // Animation tab - just show the animation timeline
                            if let Some(entity) = resources.editor_state.selected_entity {
                                if let Ok((
                                    _,
                                    transform,
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                    _, // AnimatorController
                                    _, // Tilemap
                                )) = queries.p0().get_mut(entity)
                                {
                                    let animation_player_opt =
                                        animation_player_query.get_mut(entity).ok();
                                    super::animation::animation_editor_ui(
                                        ui,
                                        &mut resources.animation_editor_state,
                                        animation_player_opt.map(|mut p| p.into_inner()),
                                        transform.as_deref(),
                                    );
                                } else {
                                    ui.centered_and_justified(|ui| {
                                        ui.label("Select an entity with AnimationPlayer");
                                    });
                                }
                            } else {
                                ui.centered_and_justified(|ui| {
                                    ui.label("Select an entity to view animation");
                                });
                            }
                        }
                    }

                    // Handle prefab spawning
                    if let Some((prefab_id, position)) =
                        resources.editor_state.prefab_spawn_request.clone()
                    {
                        if let Some(prefab) = resources.prefab_registry.prefabs.get(&prefab_id) {
                            super::prefabs::instantiate_prefab(
                                prefab,
                                position,
                                &mut commands,
                                &mut meshes,
                                &mut materials,
                            );
                        }
                        resources.editor_state.prefab_spawn_request = None;
                    }
                });
        }

        // Prefab Creation Modal
        if resources.editor_state.show_prefab_creation_modal {
            egui::Window::new("Create Prefab")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.set_min_width(300.0);

                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        ui.text_edit_singleline(&mut resources.editor_state.prefab_creation_name);
                    });

                    ui.horizontal(|ui| {
                        ui.label("Path:");
                        ui.text_edit_singleline(&mut resources.editor_state.prefab_creation_path);
                    });

                    ui.label("Description:");
                    ui.text_edit_multiline(&mut resources.editor_state.prefab_creation_desc);

                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            resources.editor_state.show_prefab_creation_modal = false;
                        }

                        if ui.button("Create").clicked() {
                            if let Some(entity) = resources.editor_state.selected_entity {
                                // We need to access the query again here.
                                // Since we are inside the system, we can use the passed queries.
                                // However, we need to be careful about borrowing.
                                // The queries are passed as `mut queries: ParamSet<...>`.
                                // We need `queries.p1()` which is the prefab_query.

                                let name = resources.editor_state.prefab_creation_name.clone();
                                let desc = resources.editor_state.prefab_creation_desc.clone();
                                let path = resources.editor_state.prefab_creation_path.clone();

                                let _ = resources.prefab_registry.create_prefab_from_entity(
                                    &name,
                                    &desc,
                                    "assets/icons/game_engine_logo.png", // Default icon
                                    entity,
                                    &queries.p1(),
                                    &materials,
                                    &resources.editor_state.project_root,
                                );

                                resources.editor_state.show_prefab_creation_modal = false;
                            }
                        }
                    });
                });
        }

        // Central Panel (Viewport / Script / Animator)
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                match resources.editor_state.active_view {
                    super::EditorView::Script => {
                        let project_root = resources.editor_state.project_root.clone();
                        let mut script_found = false;

                        if let Some(entity) = resources.editor_state.editing_script_for {
                            if let Ok(components) = queries.p0().get(entity) {
                                // Index 10 is Option<&EntityScript>
                                if let Some(entity_script) = components.10 {
                                    if let Some(script_id) = entity_script.script_id {
                                        if let Some(script) =
                                            resources.script_registry.get_script_mut(script_id)
                                        {
                                            nodes_ui(ui, script, project_root.clone());
                                            script_found = true;
                                        }
                                    }
                                }
                            }
                        }

                        if !script_found {
                            ui.centered_and_justified(|ui| {
                                ui.label("No script selected. Select an entity with a script or create a new one.");
                            });
                        }
                    }
                    super::EditorView::Animator => {
                        // Animator View - show inline in central panel
                        let mut handled = false;
                        if let Some(entity) = resources.editor_state.selected_entity {
                            if let Ok((
                                _,
                                _,
                                _,
                                _,
                                _,
                                _,
                                _,
                                _,
                                _,
                                _,
                                _,
                                _,
                                _,
                                mut controller,
                                _,
                            )) = queries.p0().get_mut(entity)
                            {
                                if let Some(mut controller) = controller {
                                    animator_central_panel(
                                        ui,
                                        &mut resources.animator_state,
                                        Some(&mut *controller),
                                    );
                                    handled = true;
                                }
                            }
                        }
                        
                        if !handled {
                             animator_central_panel(
                                ui,
                                &mut resources.animator_state,
                                None,
                            );
                        }
                    }
                    super::EditorView::UI => {
                        // UI Builder View - Unity-style UI editing
                        ui_builder_central_panel(
                            ui,
                            &mut resources.ui_editor_state,
                            &mut commands,
                            &mut resources.editor_state,
                            &resources.script_registry,
                            &mut queries,
                            &resources.asset_server,
                            &ui_texture_ids,
                        );
                    }
                    _ => {
                        // 3D/2D Viewport Overlay
                        let rect = ui.available_rect_before_wrap();

                        // Top Left Toolbar
                        ui.allocate_ui_at_rect(rect, |ui| {
                            ui.horizontal(|ui| {
                                ui.add_space(8.0);
                                if ui
                                    .selectable_label(
                                        resources.editor_state.tool_mode == super::ToolMode::Select,
                                        "←",
                                    )
                                    .on_hover_text("Select (Q)")
                                    .clicked()
                                {
                                    resources.editor_state.tool_mode = super::ToolMode::Select;
                                }
                                if ui
                                    .selectable_label(
                                        resources.editor_state.tool_mode == super::ToolMode::Move,
                                        "↕",
                                    )
                                    .on_hover_text("Move (W)")
                                    .clicked()
                                {
                                    resources.editor_state.tool_mode = super::ToolMode::Move;
                                }
                                if ui
                                    .selectable_label(
                                        resources.editor_state.tool_mode == super::ToolMode::Rotate,
                                        "↻",
                                    )
                                    .on_hover_text("Rotate (E)")
                                    .clicked()
                                {
                                    resources.editor_state.tool_mode = super::ToolMode::Rotate;
                                }
                                if ui
                                    .selectable_label(
                                        resources.editor_state.tool_mode == super::ToolMode::Scale,
                                        "⊞",
                                    )
                                    .on_hover_text("Scale (R)")
                                    .clicked()
                                {
                                    resources.editor_state.tool_mode = super::ToolMode::Scale;
                                }
                                ui.separator();
                            });
                        });

                        // Top Right View Options
                        ui.allocate_ui_at_rect(rect, |ui| {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                                ui.add_space(8.0);
                                let _ = ui.button("☀").on_hover_text("Light");
                                if ui
                                    .selectable_label(resources.editor_state.show_grid, "Grid")
                                    .clicked()
                                {
                                    resources.editor_state.show_grid =
                                        !resources.editor_state.show_grid;
                                }
                                let _ = ui.button("◎").on_hover_text("View");
                            });
                        });

                        // Top Center Label
                        ui.allocate_ui_at_rect(rect, |ui| {
                            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                                ui.add_space(10.0);
                                let view_name = match resources.editor_state.active_view {
                                    super::EditorView::View3D => "Perspectiva",
                                    super::EditorView::View2D => "2D View",
                                    super::EditorView::UI => "UI Builder",
                                    super::EditorView::Script => "Script",
                                    super::EditorView::Animator => "Animator",
                                };
                                let tool_name = match resources.editor_state.tool_mode {
                                    super::ToolMode::Select => "Select",
                                    super::ToolMode::Move => "Move",
                                    super::ToolMode::Rotate => "Rotate",
                                    super::ToolMode::Scale => "Scale",
                                };
                                ui.label(
                                    egui::RichText::new(format!("{} | {}", view_name, tool_name))
                                        .color(egui::Color32::from_gray(180)),
                                );
                            });
                        });
                    }
                }
            });
    }

    super::sprite_editor::sprite_editor_ui(
        &mut contexts,
        &mut resources.sprite_editor_state,
        &mut commands,
        &mut resources.textures,
    );

    super::voxel_editor::voxel_editor_ui(
        &mut contexts,
        &mut resources.voxel_editor_state,
        &mut commands,
        &mut meshes,
        &mut materials,
    );

    // Spritesheet Editor (manages its own window)
    super::spritesheet::spritesheet_editor_ui(
        &mut contexts,
        &mut resources.spritesheet_state,
        &resources.asset_server,
        &resources.textures,
    );

    // Skeleton Editor Window
    if resources.skeleton_state.is_open {
        let Some(ctx) = contexts.try_ctx_mut() else {
            return;
        };
        let mut is_open = resources.skeleton_state.is_open;
        egui::Window::new("🦴 Skeleton Editor")
            .open(&mut is_open)
            .default_size([500.0, 600.0])
            .resizable(true)
            .show(ctx, |ui| {
                super::skeleton::skeleton_editor_ui(
                    ui,
                    &mut resources.skeleton_state,
                    &mut commands,
                );
            });
        resources.skeleton_state.is_open = is_open;
    }

    // Export Window
    if resources.export_state.is_open {
        let Some(ctx) = contexts.try_ctx_mut() else {
            return;
        };
        let mut is_open = resources.export_state.is_open;
        egui::Window::new("📦 Exportar Juego")
            .open(&mut is_open)
            .default_size([450.0, 550.0])
            .resizable(true)
            .show(ctx, |ui| {
                super::export::export_ui(ui, &mut resources.export_state, &mut resources.template_manager);
            });
        resources.export_state.is_open = is_open;
    }

    // Animator Window
    if resources.animator_state.is_open {
        let Some(ctx) = contexts.try_ctx_mut() else {
            return;
        };

        // Get available clips from selected entity
        let mut available_clips: Vec<String> = Vec::new();
        if let Some(entity) = resources.editor_state.selected_entity {
            if let Ok(animator) = spritesheet_animator_query.get(entity) {
                if let Some(config) = &animator.config {
                    available_clips.extend(config.animations.keys().cloned());
                }
            }
            // Also add from AnimationPlayer if needed
            if let Ok(player) = animation_player_query.get(entity) {
                // AnimationPlayer doesn't expose a list of clips easily unless we query the assets
                // For now, we rely on SpritesheetAnimator for sprite animations
            }
        }

        // Create a temporary AnimatorController for the editor if none exists
        // In a full implementation, this would be queried from the selected entity
        // Get AnimatorController from selected entity
        // Get AnimatorController from selected entity
        let mut handled = false;
        if let Some(entity) = resources.editor_state.selected_entity {
            if let Ok((_, _, _, _, _, _, _, _, _, _, _, _, _, mut controller, _)) =
                queries.p0().get_mut(entity)
            {
                if let Some(mut controller) = controller {
                    super::animator::animator_editor_ui(
                        ctx,
                        &mut resources.animator_state,
                        controller.into_inner(),
                        &available_clips,
                    );
                    handled = true;
                }
            }
        }

        if !handled {
            // Show window with warning if no controller found
            let mut is_open = resources.animator_state.is_open;
            egui::Window::new("🎮 Animator")
                .open(&mut is_open)
                .show(ctx, |ui| {
                    ui.label("No AnimatorController found on selected entity.");
                    ui.label("Please select an entity with an AnimatorController component.");
                });
            resources.animator_state.is_open = is_open;
        }
    }

    // Tilemap Editor Window
    if let Some(entity) = resources.tilemap_state.editing_tilemap {
        // Verify entity still exists and has Tilemap component
        if let Ok((_, _, _, _, _, _, _, _, _, _, _, _, _, _, (mut tilemap, _, _, _, _, _, _, _, _))) =
            queries.p0().get_mut(entity)
        {
            if let Some(mut tilemap) = tilemap {
                if let Some(ctx) = contexts.try_ctx_mut() {
                    let mut is_open = true;
                    egui::Window::new("🗺️ Tilemap Editor")
                        .open(&mut is_open)
                        .default_size([300.0, 500.0])
                        .resizable(true)
                        .show(ctx, |ui| {
                            super::tilemap::tilemap_editor_ui(
                                ui,
                                &mut tilemap,
                                &mut resources.tilemap_state,
                                &resources.tileset_registry,
                                &resources.textures,
                            );
                        });

                    if !is_open {
                        resources.tilemap_state.editing_tilemap = None;
                    }
                }
            }
        } else {
            // Entity no longer valid
            resources.tilemap_state.editing_tilemap = None;
        }
    }
}
fn top_bar(
    ctx: &egui::Context,
    _commands: &mut Commands,
    _meshes: &mut Assets<Mesh>,
    _materials: &mut Assets<StandardMaterial>,
    editor_state: &mut EditorState,
    _save_events: &mut EventWriter<SaveSceneRequest>,
    _load_events: &mut EventWriter<LoadSceneRequest>,
    game_control: &mut super::GameControl,
    sprite_editor_state: &mut super::sprite_editor::SpriteEditorState,
    voxel_editor_state: &mut super::voxel_editor::VoxelEditorState,
    terrain_tools: &mut super::terrain::TerrainTools,
    terrain_query: &Query<Entity, With<super::terrain::Terrain>>,
    spritesheet_state: &mut super::spritesheet::SpritesheetEditorState,
    skeleton_state: &mut super::skeleton::SkeletonEditorState,
    export_state: &mut super::export::ExportState,
    animator_state: &mut super::animator::AnimatorEditorState,
    camera_settings_query: &mut Query<
        &mut super::camera::CameraSettings,
        With<super::camera::EditorCamera>,
    >,
    ui_editor_state: &mut super::ui_editor::UIEditorState,
    game_systems_state: &mut super::game_systems_ui::GameSystemsUIState,
) {
    egui::TopBottomPanel::top("top_bar")
        .exact_height(48.0)
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.add_space(8.0);

                // Left: Menus
                ui.menu_button("Escena", |ui| {
                    if ui.button("💾 Guardar Escena").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Scene", &["scn", "ron"])
                            .save_file()
                        {
                            _save_events.send(SaveSceneRequest { path });
                        }
                        ui.close_menu();
                    }
                    if ui.button("📂 Cargar Escena").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Scene", &["scn", "ron"])
                            .pick_file()
                        {
                            _load_events.send(LoadSceneRequest { path });
                        }
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("🆕 Nueva Escena").clicked() {
                        // Clear scene (basic implementation)
                        ui.close_menu();
                    }
                });
                ui.menu_button("Proyecto", |ui| {
                    if ui.button("⚙️ Configuración").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("📦 Build / Exportar").clicked() {
                        export_state.is_open = true;
                        ui.close_menu();
                    }
                });
                ui.menu_button("Depurar", |ui| {
                    if ui.button("🔍 Mostrar FPS").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("📊 Estadísticas").clicked() {
                        ui.close_menu();
                    }
                });
                ui.menu_button("Editor", |ui| {
                    if ui.button("🎨 Sprite Editor").clicked() {
                        sprite_editor_state.is_open = true;
                        ui.close_menu();
                    }
                    if ui.button("🧊 Voxel Editor").clicked() {
                        voxel_editor_state.is_open = true;
                        ui.close_menu();
                    }
                    if ui.button("✂️ Slice Sprite").clicked() {
                        sprite_editor_state.is_open = true;
                        ui.close_menu();
                    }
                    if ui.button("🔢 Sorting Layers").clicked() {
                        editor_state.show_sorting_layer_editor = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if terrain_query.is_empty() {
                        if ui.button("➕ Create Terrain").clicked() {
                            super::terrain::spawn_terrain(_commands, _meshes, _materials);
                            ui.close_menu();
                        }
                    } else {
                        if ui.button("🗑️ Delete Terrain").clicked() {
                            for entity in terrain_query.iter() {
                                _commands.entity(entity).despawn_recursive();
                            }
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    if ui.button("🎮 Animator").clicked() {
                        animator_state.is_open = true;
                        editor_state.active_view = super::EditorView::Animator;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("🎨 UI Editor").clicked() {
                        ui_editor_state.is_open = true;
                        ui.close_menu();
                    }
                });
                ui.menu_button("📷 Camera", |ui| {
                    if let Ok(mut settings) = camera_settings_query.get_single_mut() {
                        ui.label("Camera Settings");
                        ui.separator();
                        ui.checkbox(&mut settings.pixel_perfect, "Pixel Perfect");
                        ui.add(egui::Slider::new(&mut settings.zoom, 0.1..=10.0).text("Zoom"));
                    } else {
                        ui.label("No Editor Camera found");
                    }
                });
                ui.menu_button("Ayuda", |ui| {
                    if ui.button("📖 Documentación").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("ℹ️ Acerca de").clicked() {
                        ui.close_menu();
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(8.0);

                    // Right: Playback Controls
                    if ui
                        .button(egui::RichText::new(" ⏹ ").size(16.0))
                        .on_hover_text("Stop")
                        .clicked()
                    {
                        game_control.state = super::GameState::Stopped;
                    }
                    if ui
                        .button(egui::RichText::new(" ⏸ ").size(16.0))
                        .on_hover_text("Pause")
                        .clicked()
                    {
                        game_control.state = super::GameState::Paused;
                    }
                    if ui
                        .button(
                            egui::RichText::new(" ▶ ")
                                .color(if game_control.state == super::GameState::Running {
                                    egui::Color32::GREEN
                                } else {
                                    egui::Color32::WHITE
                                })
                                .size(16.0),
                        )
                        .on_hover_text("Play")
                        .clicked()
                    {
                        game_control.state = super::GameState::Running;
                    }

                    ui.separator();

                    // Center: View Toggles (2D | 3D | Script)
                    // We use a centered layout within the remaining space
                    let available_width = ui.available_width();
                    let center_group_width = 180.0; // Approx width of the group
                    let spacing = (available_width - center_group_width) / 2.0;

                    if spacing > 0.0 {
                        ui.add_space(spacing);
                    }

                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(
                                editor_state.active_view == super::EditorView::View2D,
                                "2D",
                            )
                            .clicked()
                        {
                            editor_state.active_view = super::EditorView::View2D;
                        }
                        if ui
                            .selectable_label(
                                editor_state.active_view == super::EditorView::View3D,
                                "3D",
                            )
                            .clicked()
                        {
                            editor_state.active_view = super::EditorView::View3D;
                        }
                        if ui
                            .selectable_label(
                                editor_state.active_view == super::EditorView::Script,
                                "Script",
                            )
                            .clicked()
                        {
                            editor_state.active_view = super::EditorView::Script;
                        }
                        ui.separator();
                        if ui
                            .selectable_label(
                                editor_state.active_view == super::EditorView::UI,
                                "UI",
                            )
                            .clicked()
                        {
                            editor_state.active_view = super::EditorView::UI;
                        }
                    });
                });
            });
        });
}

/// Animator central panel - Unity-style animator view with node canvas
fn animator_central_panel(
    ui: &mut egui::Ui,
    animator_state: &mut super::animator::AnimatorEditorState,
    controller_opt: Option<&mut super::animator::AnimatorController>,
) {
    use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2 as EguiVec2};

    if let Some(controller) = controller_opt {
        ui.horizontal(|ui| {
            // Left Panel: Parameters + Animation Clips
            egui::SidePanel::left("animator_params_panel")
                .resizable(true)
                .default_width(180.0)
                .show_inside(ui, |ui| {
                    // Parameters section
                    ui.heading("Parameters");
                    ui.separator();

                    let mut param_to_remove: Option<usize> = None;
                    for (i, param) in controller.parameters.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            let type_str = match param.param_type {
                                super::animator::ParameterType::Float => "🔢",
                                super::animator::ParameterType::Bool => "☑",
                                super::animator::ParameterType::Trigger => "⚡",
                            };
                            ui.label(type_str);
                            let mut name = param.name.clone();
                            if ui
                                .add(egui::TextEdit::singleline(&mut name).desired_width(80.0))
                                .changed()
                            {
                                param.name = name;
                            }
                            match param.param_type {
                                super::animator::ParameterType::Float => {
                                    ui.add(egui::DragValue::new(&mut param.float_value).speed(0.1));
                                }
                                _ => {
                                    ui.checkbox(&mut param.bool_value, "");
                                }
                            }
                            if ui.small_button("🗑").clicked() {
                                param_to_remove = Some(i);
                            }
                        });
                    }
                    if let Some(i) = param_to_remove {
                        controller.parameters.remove(i);
                    }

                    ui.horizontal(|ui| {
                        if ui.button("+ Float").clicked() {
                            controller
                                .parameters
                                .push(super::animator::AnimatorParameter {
                                    name: format!("Speed"),
                                    param_type: super::animator::ParameterType::Float,
                                    ..Default::default()
                                });
                        }
                        if ui.button("+ Bool").clicked() {
                            controller
                                .parameters
                                .push(super::animator::AnimatorParameter {
                                    name: format!("isGrounded"),
                                    param_type: super::animator::ParameterType::Bool,
                                    ..Default::default()
                                });
                        }
                    });
                    if ui.button("+ Trigger").clicked() {
                        controller
                            .parameters
                            .push(super::animator::AnimatorParameter {
                                name: format!("Jump"),
                                param_type: super::animator::ParameterType::Trigger,
                                ..Default::default()
                            });
                    }

                    ui.separator();
                    ui.heading("Animation Clips");

                    // Show current clips (TODO: link to actual AnimationPlayer)
                    ui.label("  ● Idle.anim");
                    ui.label("  ● Run.anim");
                    ui.label("  ● Jump_Start.anim");
                });

            // Right Panel: Inspector
            egui::SidePanel::right("animator_inspector_panel")
                .resizable(true)
                .default_width(220.0)
                .show_inside(ui, |ui| {
                    ui.heading("Inspector");
                    ui.separator();

                    if let Some(ref selected) = animator_state.selected_state {
                        ui.label(egui::RichText::new(format!("State: {}", selected)).strong());
                        ui.separator();

                        if let Some(state) = controller.states.get(selected) {
                            ui.label(format!(
                                "Clip: {}",
                                if state.clip_name.is_empty() {
                                    "None"
                                } else {
                                    &state.clip_name
                                }
                            ));
                            ui.label(format!("Speed: {}", state.speed));
                            ui.label(format!("Loop: {}", state.looping));
                        }
                    } else if let Some(idx) = animator_state.selected_transition {
                        if let Some(transition) = controller.transitions.get(idx) {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} → {}",
                                    transition.from, transition.to
                                ))
                                .strong(),
                            );
                            ui.separator();

                            ui.checkbox(&mut false, "Has Exit Time");
                            ui.label("Exit Time: 0.85");
                            ui.label("Transition Duration: 0.25");

                            ui.separator();
                            ui.heading("Conditions");
                            for cond in &transition.conditions {
                                ui.label(format!(
                                    "{} {} {}",
                                    cond.param_name,
                                    cond.operator.as_str(),
                                    cond.value
                                ));
                            }
                        }
                    } else {
                        ui.label("Select a state or transition");
                    }
                });

            // Central canvas
            egui::CentralPanel::default()
                .frame(egui::Frame::default().fill(Color32::from_rgb(30, 32, 38)))
                .show_inside(ui, |ui| {
                    let available = ui.available_size();
                    let (response, painter) =
                        ui.allocate_painter(available, Sense::click_and_drag());
                    let canvas_rect = response.rect;

                    // Draw grid
                    let grid_spacing = 50.0;
                    let grid_color = Color32::from_rgb(40, 42, 48);
                    let mut x = canvas_rect.min.x;
                    while x < canvas_rect.max.x {
                        painter.line_segment(
                            [
                                Pos2::new(x, canvas_rect.min.y),
                                Pos2::new(x, canvas_rect.max.y),
                            ],
                            Stroke::new(1.0, grid_color),
                        );
                        x += grid_spacing;
                    }
                    let mut y = canvas_rect.min.y;
                    while y < canvas_rect.max.y {
                        painter.line_segment(
                            [
                                Pos2::new(canvas_rect.min.x, y),
                                Pos2::new(canvas_rect.max.x, y),
                            ],
                            Stroke::new(1.0, grid_color),
                        );
                        y += grid_spacing;
                    }

                    // Draw Entry, Any State, Exit
                    let entry_pos = Pos2::new(canvas_rect.min.x + 120.0, canvas_rect.min.y + 80.0);
                    let any_state_pos =
                        Pos2::new(canvas_rect.min.x + 120.0, canvas_rect.min.y + 200.0);
                    let exit_pos = Pos2::new(canvas_rect.min.x + 120.0, canvas_rect.min.y + 320.0);

                    // Entry node
                    painter.rect_filled(
                        Rect::from_center_size(entry_pos, EguiVec2::new(80.0, 30.0)),
                        15.0,
                        Color32::from_rgb(50, 180, 80),
                    );
                    painter.text(
                        entry_pos,
                        egui::Align2::CENTER_CENTER,
                        "Entry",
                        egui::FontId::proportional(11.0),
                        Color32::WHITE,
                    );

                    // Any State node
                    painter.rect_filled(
                        Rect::from_center_size(any_state_pos, EguiVec2::new(80.0, 30.0)),
                        15.0,
                        Color32::from_rgb(80, 180, 180),
                    );
                    painter.text(
                        any_state_pos,
                        egui::Align2::CENTER_CENTER,
                        "Any State",
                        egui::FontId::proportional(11.0),
                        Color32::WHITE,
                    );

                    // Exit node
                    painter.rect_filled(
                        Rect::from_center_size(exit_pos, EguiVec2::new(80.0, 30.0)),
                        15.0,
                        Color32::from_rgb(180, 80, 80),
                    );
                    painter.text(
                        exit_pos,
                        egui::Align2::CENTER_CENTER,
                        "Exit",
                        egui::FontId::proportional(11.0),
                        Color32::WHITE,
                    );

                    // Draw state nodes
                    let node_size = EguiVec2::new(100.0, 40.0);
                    let state_names: Vec<String> = controller.states.keys().cloned().collect();
                    for name in &state_names {
                        if let Some(state) = controller.states.get(name) {
                            let node_pos = Pos2::new(
                                canvas_rect.min.x + state.position[0],
                                canvas_rect.min.y + state.position[1],
                            );
                            let node_rect = Rect::from_center_size(node_pos, node_size);

                            let is_default = controller.default_state.as_ref() == Some(name);
                            let is_selected = animator_state.selected_state.as_ref() == Some(name);
                            let color = if is_default {
                                Color32::from_rgb(220, 120, 50)
                            } else {
                                Color32::from_rgb(60, 140, 180)
                            };

                            painter.rect_filled(node_rect, 4.0, color);
                            if is_selected {
                                painter.rect_stroke(
                                    node_rect,
                                    4.0,
                                    Stroke::new(2.0, Color32::YELLOW),
                                );
                            }
                            painter.text(
                                node_pos,
                                egui::Align2::CENTER_CENTER,
                                name,
                                egui::FontId::proportional(12.0),
                                Color32::WHITE,
                            );
                        }
                    }

                    // Draw transitions
                    for transition in &controller.transitions {
                        let from_pos = controller.states.get(&transition.from).map(|s| {
                            Pos2::new(
                                canvas_rect.min.x + s.position[0],
                                canvas_rect.min.y + s.position[1],
                            )
                        });
                        let to_pos = controller.states.get(&transition.to).map(|s| {
                            Pos2::new(
                                canvas_rect.min.x + s.position[0],
                                canvas_rect.min.y + s.position[1],
                            )
                        });

                        if let (Some(from), Some(to)) = (from_pos, to_pos) {
                            // Draw arrow line
                            painter.arrow(from, to - from, Stroke::new(2.0, Color32::WHITE));
                        }
                    }

                    // Context menu for adding states
                    response.context_menu(|ui| {
                        if ui.button("➕ Add State").clicked() {
                            let pos = response
                                .interact_pointer_pos()
                                .unwrap_or(Pos2::new(250.0, 200.0));
                            let state_name = format!("State{}", controller.states.len());
                            let new_state = super::animator::AnimatorState {
                                name: state_name.clone(),
                                position: [pos.x - canvas_rect.min.x, pos.y - canvas_rect.min.y],
                                ..Default::default()
                            };
                            controller.add_state(new_state);
                            ui.close_menu();
                        }
                    });

                    // Handle clicks on nodes
                    if response.clicked() {
                        animator_state.selected_state = None;
                        if let Some(click_pos) = response.interact_pointer_pos() {
                            for name in &state_names {
                                if let Some(state) = controller.states.get(name) {
                                    let node_pos = Pos2::new(
                                        canvas_rect.min.x + state.position[0],
                                        canvas_rect.min.y + state.position[1],
                                    );
                                    let node_rect = Rect::from_center_size(node_pos, node_size);
                            if node_rect.contains(click_pos) {
                                        animator_state.selected_state = Some(name.clone());
                                        break;
                                    }
                                }
                            }
                        }
                    }
                });
        });
    }
}

/// UI Builder central panel - Unity-style UI editing canvas
fn ui_builder_central_panel<Q>(
    ui: &mut egui::Ui,
    ui_editor_state: &mut super::ui_editor::UIEditorState,
    _commands: &mut Commands,
    editor_state: &mut super::EditorState,
    script_registry: &super::ScriptRegistry,
    _queries: &mut Q,
    _asset_server: &AssetServer,
    texture_ids: &std::collections::HashMap<String, egui::TextureId>,
) {
    use super::ui_editor::{UIBuilderElement, UIBuilderElementType};
    
    let left_width = 220.0;
    let right_width = 280.0;
    let available = ui.available_rect_before_wrap();
    
    // Collect element creation requests
    let mut element_to_create: Option<UIBuilderElementType> = None;
    let mut element_to_delete: Option<u64> = None;
    
    ui.horizontal(|ui| {
        // LEFT PANEL: Toolbox + Hierarchy
        ui.vertical(|ui| {
            ui.set_width(left_width);
            ui.set_min_height(available.height());
            
            // TOOLBOX section
            egui::Frame::none()
                .fill(egui::Color32::from_rgb(18, 20, 24))
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.set_width(left_width - 16.0);
                    
                    ui.label(egui::RichText::new("TOOLBOX").strong().color(egui::Color32::from_gray(180)));
                    ui.add_space(4.0);
                    
                    // Button grid
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::Button::new("🖥\nButton").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::Button);
                        }
                        if ui.add(egui::Button::new("Tт\nLabel").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::Label);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::Button::new("🖼\nImage").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::Image);
                        }
                        if ui.add(egui::Button::new("⬜\nPanel").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::Panel);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::Button::new("🖼🔘\nImgBtn").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::ImageButton);
                        }
                        if ui.add(egui::Button::new("☰\nList").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::Dropdown);
                        }
                        if ui.add(egui::Button::new("☑\nCheckbox").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::Checkbox);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::Button::new("⚡\nToggle").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::Toggle);
                        }
                        if ui.add(egui::Button::new("🎚\nSlider").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::Slider);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::Button::new("✏\nTextField").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::TextField);
                        }
                        if ui.add(egui::Button::new("📊\nProgress").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::ProgressBar);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::Button::new("🪟\nWindow").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::Window);
                        }
                        if ui.add(egui::Button::new("📜\nScroll").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::ScrollView);
                        }
                        if ui.add(egui::Button::new("★\nIcon").min_size(egui::vec2(50.0, 50.0))).clicked() {
                            element_to_create = Some(UIBuilderElementType::Icon);
                        }
                    });
                });
            
            ui.add_space(8.0);
            
            // HIERARCHY section
            egui::Frame::none()
                .fill(egui::Color32::from_rgb(18, 20, 24))
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.set_width(left_width - 16.0);
                    
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("HIERARCHY").strong().color(egui::Color32::from_gray(180)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("+").on_hover_text("Add element").clicked() {
                                element_to_create = Some(UIBuilderElementType::Label);
                            }
                        });
                    });
                    ui.add_space(4.0);
                    
                    egui::ScrollArea::vertical()
                        .max_height(available.height() * 0.4)
                        .show(ui, |ui| {
                            // Root canvas
                            let canvas_selected = ui_editor_state.selected_ui_element.is_none();
                            let canvas_response = ui.selectable_label(canvas_selected, "🖥 UICanvas");
                            if canvas_response.clicked() {
                                ui_editor_state.selected_ui_element = None;
                            }
                            
                            // Show elements
                            for element in &ui_editor_state.elements {
                                let is_selected = ui_editor_state.selected_ui_element == Some(element.id);
                                let icon = match element.element_type {
                                    UIBuilderElementType::Label => "📝",
                                    UIBuilderElementType::Button => "🔘",
                                    UIBuilderElementType::Panel => "⬜",
                                    UIBuilderElementType::Image => "🖼",
                                    UIBuilderElementType::ProgressBar => "📊",
                                    UIBuilderElementType::Slider => "🎚",
                                    UIBuilderElementType::TextField => "✏",
                                    UIBuilderElementType::Checkbox => "☑",
                                    UIBuilderElementType::Toggle => "⚡",
                                    UIBuilderElementType::Dropdown => "▼",
                                    UIBuilderElementType::Canvas => "🖥",
                                    UIBuilderElementType::Window => "🪟",
                                    UIBuilderElementType::ScrollView => "📜",
                                    UIBuilderElementType::Icon => "★",
                                    UIBuilderElementType::Spacer => "⬛",
                                    UIBuilderElementType::Divider => "—",
                                    UIBuilderElementType::ImageButton => "🖼🔘",
                                };
                                let label = format!("  {} {}", icon, element.name);
                                let response = ui.selectable_label(is_selected, label);
                                if response.clicked() {
                                    ui_editor_state.selected_ui_element = Some(element.id);
                                }
                                response.context_menu(|ui| {
                                    if ui.button("🗑 Delete").clicked() {
                                        element_to_delete = Some(element.id);
                                        ui.close_menu();
                                    }
                                });
                            }
                            
                            if ui_editor_state.elements.is_empty() {
                                ui.label(egui::RichText::new("  (empty)").color(egui::Color32::from_gray(100)));
                            }
                        });
                });
        });
        
        // CENTER: Canvas Preview
        ui.vertical(|ui| {
            let center_width = (available.width() - left_width - right_width - 40.0).max(200.0);
            ui.set_width(center_width);
            
            // Collect save/load actions
            let mut do_save = false;
            let mut do_load = false;
            
            // Toolbar
            ui.horizontal(|ui| {
                ui.label("File:");
                if ui.button("💾").on_hover_text("Save UI Scene").clicked() {
                    do_save = true;
                }
                if ui.button("📂").on_hover_text("Load UI Scene").clicked() {
                    do_load = true;
                }
                if let Some(file) = &ui_editor_state.current_file {
                    ui.label(egui::RichText::new(file.split('/').last().unwrap_or(file)).color(egui::Color32::from_gray(150)));
                }
                if ui_editor_state.is_dirty {
                    ui.label(egui::RichText::new("*").color(egui::Color32::YELLOW));
                }
                ui.separator();
                
                ui.label(format!("Zoom: {:.0}%", ui_editor_state.canvas_zoom * 100.0));
                ui.add(egui::Slider::new(&mut ui_editor_state.canvas_zoom, 0.25..=2.0).show_value(false));
                ui.separator();
                
                ui.checkbox(&mut ui_editor_state.snap_to_grid, "Snap");
                ui.checkbox(&mut ui_editor_state.show_grid, "Grid");
            });
            
            // Handle save
            if do_save {
                let path = ui_editor_state.current_file.clone().unwrap_or_else(|| "ui_scene.ui.json".to_string());
                match super::ui_editor::save_ui_scene(ui_editor_state, &path, &editor_state.project_root) {
                    Ok(_) => {
                        ui_editor_state.current_file = Some(path);
                        ui_editor_state.is_dirty = false;
                    }
                    Err(e) => eprintln!("Save error: {}", e),
                }
            }
            
            // Handle load
            if do_load {
                let path = "ui_scene.ui.json";
                match super::ui_editor::load_ui_scene(path, &editor_state.project_root) {
                    Ok(elements) => {
                        ui_editor_state.elements = elements;
                        ui_editor_state.current_file = Some(path.to_string());
                        ui_editor_state.is_dirty = false;
                        ui_editor_state.selected_ui_element = None;
                        // Update next_element_id
                        ui_editor_state.next_element_id = ui_editor_state.elements.iter().map(|e| e.id).max().unwrap_or(0) + 1;
                    }
                    Err(e) => eprintln!("Load error: {}", e),
                }
            }
            
            ui.separator();
            
            // Canvas area
            let canvas_rect = ui.available_rect_before_wrap();
            let canvas_response = ui.allocate_rect(canvas_rect, egui::Sense::click_and_drag());
            
            let painter = ui.painter_at(canvas_rect);
            
            // Background
            painter.rect_filled(canvas_rect, 0.0, egui::Color32::from_rgb(25, 30, 40));
            
            // Draw grid if enabled
            if ui_editor_state.show_grid {
                let grid_color = egui::Color32::from_rgba_unmultiplied(50, 55, 65, 80);
                let grid_step = ui_editor_state.grid_size * ui_editor_state.canvas_zoom;
                
                let mut x = canvas_rect.min.x;
                while x < canvas_rect.max.x {
                    painter.line_segment(
                        [egui::pos2(x, canvas_rect.min.y), egui::pos2(x, canvas_rect.max.y)],
                        egui::Stroke::new(1.0, grid_color),
                    );
                    x += grid_step;
                }
                
                let mut y = canvas_rect.min.y;
                while y < canvas_rect.max.y {
                    painter.line_segment(
                        [egui::pos2(canvas_rect.min.x, y), egui::pos2(canvas_rect.max.x, y)],
                        egui::Stroke::new(1.0, grid_color),
                    );
                    y += grid_step;
                }
            }
            
            // Draw elements on canvas
            let canvas_center = canvas_rect.center();
            let zoom = ui_editor_state.canvas_zoom;
            
            for element in &ui_editor_state.elements {
                let x = canvas_center.x + element.x * zoom;
                let y = canvas_center.y + element.y * zoom;
                let w = element.width * zoom;
                let h = element.height * zoom;
                
                let elem_rect = egui::Rect::from_center_size(
                    egui::pos2(x, y),
                    egui::vec2(w, h),
                );
                
                let is_selected = ui_editor_state.selected_ui_element == Some(element.id);
                
                // Draw element based on type
                let bg_color = egui::Color32::from_rgba_unmultiplied(
                    (element.bg_color[0] * 255.0) as u8,
                    (element.bg_color[1] * 255.0) as u8,
                    (element.bg_color[2] * 255.0) as u8,
                    (element.bg_color[3] * 255.0) as u8,
                );
                let text_color = egui::Color32::from_rgba_unmultiplied(
                    (element.text_color[0] * 255.0) as u8,
                    (element.text_color[1] * 255.0) as u8,
                    (element.text_color[2] * 255.0) as u8,
                    (element.text_color[3] * 255.0) as u8,
                );
                let border_color = egui::Color32::from_rgba_unmultiplied(
                    (element.border_color[0] * 255.0) as u8,
                    (element.border_color[1] * 255.0) as u8,
                    (element.border_color[2] * 255.0) as u8,
                    (element.border_color[3] * 255.0) as u8,
                );
                
                match element.element_type {
                    UIBuilderElementType::Button => {
                        painter.rect_filled(elem_rect, element.corner_radius, bg_color);
                        painter.rect_stroke(elem_rect, element.corner_radius, egui::Stroke::new(element.border_width, border_color));
                        painter.text(elem_rect.center(), egui::Align2::CENTER_CENTER, &element.text, egui::FontId::proportional(element.font_size * zoom), text_color);
                    }
                    UIBuilderElementType::ImageButton => {
                        painter.rect_filled(elem_rect, element.corner_radius, bg_color);
                        painter.rect_stroke(elem_rect, element.corner_radius, egui::Stroke::new(element.border_width, border_color));
                        
                        if let Some(&tid) = texture_ids.get(&element.image_path) {
                             painter.image(tid, elem_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        } else {
                             painter.text(elem_rect.center(), egui::Align2::CENTER_CENTER, "🖼", egui::FontId::proportional(24.0 * zoom), text_color);
                        }
                    }
                    UIBuilderElementType::Label => {
                        painter.text(elem_rect.center(), egui::Align2::CENTER_CENTER, &element.text, egui::FontId::proportional(element.font_size * zoom), text_color);
                    }
                    UIBuilderElementType::Panel | UIBuilderElementType::Canvas => {
                        painter.rect_filled(elem_rect, element.corner_radius, bg_color);
                        painter.rect_stroke(elem_rect, element.corner_radius, egui::Stroke::new(element.border_width, border_color));
                    }
                    UIBuilderElementType::ScrollView => {
                        painter.rect_filled(elem_rect, element.corner_radius, bg_color);
                        painter.rect_stroke(elem_rect, element.corner_radius, egui::Stroke::new(element.border_width, border_color));
                        
                        // Draw fake scrollbar
                        let scroll_w = 12.0 * zoom;
                        let scroll_rect = egui::Rect::from_min_size(
                            egui::pos2(elem_rect.max.x - scroll_w, elem_rect.min.y),
                            egui::vec2(scroll_w, h)
                        );
                        painter.rect_filled(scroll_rect, 0.0, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 50));
                        
                        let thumb_h = h * 0.3;
                        let thumb_rect = egui::Rect::from_min_size(
                            egui::pos2(elem_rect.max.x - scroll_w + 2.0, elem_rect.min.y + 2.0),
                            egui::vec2(scroll_w - 4.0, thumb_h)
                        );
                        painter.rect_filled(thumb_rect, 4.0, egui::Color32::from_gray(100));
                    }
                    UIBuilderElementType::Window => {
                        painter.rect_filled(elem_rect, element.corner_radius, bg_color);
                        painter.rect_stroke(elem_rect, element.corner_radius, egui::Stroke::new(element.border_width, border_color));
                        let titlebar = egui::Rect::from_min_size(elem_rect.min, egui::vec2(w, 25.0 * zoom));
                        painter.rect_filled(titlebar, element.corner_radius, egui::Color32::from_rgb(60, 65, 75));
                        painter.text(titlebar.center(), egui::Align2::CENTER_CENTER, &element.text, egui::FontId::proportional(12.0 * zoom), egui::Color32::WHITE);
                    }
                    UIBuilderElementType::Image => {
                        if let Some(&tid) = texture_ids.get(&element.image_path) {
                             painter.image(tid, elem_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        } else {
                            painter.rect_filled(elem_rect, 0.0, egui::Color32::from_gray(60));
                            painter.text(elem_rect.center(), egui::Align2::CENTER_CENTER, "🖼", egui::FontId::proportional(24.0 * zoom), egui::Color32::WHITE);
                        }
                    }
                    UIBuilderElementType::Icon => {
                        if let Some(&tid) = texture_ids.get(&element.image_path) {
                             painter.image(tid, elem_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                        } else {
                             painter.text(elem_rect.center(), egui::Align2::CENTER_CENTER, &element.text, egui::FontId::proportional(element.font_size * zoom), text_color);
                        }
                    }
                    UIBuilderElementType::ProgressBar => {
                        painter.rect_filled(elem_rect, element.corner_radius, egui::Color32::from_gray(40));
                        let fill_rect = egui::Rect::from_min_size(elem_rect.min, egui::vec2(w * 0.6, h));
                        painter.rect_filled(fill_rect, element.corner_radius, egui::Color32::from_rgb(50, 180, 100));
                    }
                    UIBuilderElementType::Slider => {
                        painter.rect_filled(elem_rect, element.corner_radius, egui::Color32::from_gray(50));
                        let handle_x = elem_rect.min.x + w * 0.5;
                        painter.circle_filled(egui::pos2(handle_x, elem_rect.center().y), 8.0 * zoom, egui::Color32::from_rgb(80, 150, 220));
                    }
                    UIBuilderElementType::TextField => {
                        painter.rect_filled(elem_rect, element.corner_radius, egui::Color32::from_gray(35));
                        painter.rect_stroke(elem_rect, element.corner_radius, egui::Stroke::new(element.border_width, border_color));
                        painter.text(egui::pos2(elem_rect.min.x + 8.0, elem_rect.center().y), egui::Align2::LEFT_CENTER, &element.text, egui::FontId::proportional(element.font_size * zoom), egui::Color32::from_gray(150));
                    }
                    UIBuilderElementType::Checkbox => {
                        let box_size = 18.0 * zoom;
                        let box_rect = egui::Rect::from_min_size(elem_rect.min, egui::vec2(box_size, box_size));
                        painter.rect_filled(box_rect, element.corner_radius, egui::Color32::from_gray(50));
                        painter.rect_stroke(box_rect, element.corner_radius, egui::Stroke::new(element.border_width, border_color));
                        painter.text(egui::pos2(box_rect.max.x + 6.0, elem_rect.center().y), egui::Align2::LEFT_CENTER, &element.text, egui::FontId::proportional(element.font_size * zoom), text_color);
                    }
                    UIBuilderElementType::Toggle => {
                        let toggle_w = 40.0 * zoom;
                        let toggle_h = 20.0 * zoom;
                        let toggle_rect = egui::Rect::from_min_size(elem_rect.min, egui::vec2(toggle_w, toggle_h));
                        painter.rect_filled(toggle_rect, toggle_h * 0.5, egui::Color32::from_rgb(50, 150, 80));
                        painter.circle_filled(egui::pos2(toggle_rect.max.x - 10.0 * zoom, toggle_rect.center().y), 8.0 * zoom, egui::Color32::WHITE);
                        painter.text(egui::pos2(toggle_rect.max.x + 6.0, elem_rect.center().y), egui::Align2::LEFT_CENTER, &element.text, egui::FontId::proportional(element.font_size * zoom), text_color);
                    }
                    UIBuilderElementType::Dropdown => {
                        painter.rect_filled(elem_rect, element.corner_radius, egui::Color32::from_gray(45));
                        painter.rect_stroke(elem_rect, element.corner_radius, egui::Stroke::new(element.border_width, border_color));
                        painter.text(egui::pos2(elem_rect.min.x + 8.0, elem_rect.center().y), egui::Align2::LEFT_CENTER, &element.text, egui::FontId::proportional(element.font_size * zoom), text_color);
                        painter.text(egui::pos2(elem_rect.max.x - 15.0, elem_rect.center().y), egui::Align2::CENTER_CENTER, "▼", egui::FontId::proportional(12.0 * zoom), egui::Color32::from_gray(150));
                    }
                    UIBuilderElementType::Spacer => {
                        painter.rect_stroke(elem_rect, 0.0, egui::Stroke::new(1.0, egui::Color32::from_gray(60)));
                    }
                    UIBuilderElementType::Divider => {
                        let y = elem_rect.center().y;
                        painter.line_segment([egui::pos2(elem_rect.min.x, y), egui::pos2(elem_rect.max.x, y)], egui::Stroke::new(1.0, egui::Color32::from_gray(100)));
                    }
                }
                
                // Selection outline
                if is_selected {
                    painter.rect_stroke(elem_rect.expand(2.0), 4.0, egui::Stroke::new(2.0, egui::Color32::from_rgb(80, 160, 255)));
                    // Corner handles
                    let handle_size = 6.0;
                    for corner in [elem_rect.left_top(), elem_rect.right_top(), elem_rect.left_bottom(), elem_rect.right_bottom()] {
                        painter.rect_filled(
                            egui::Rect::from_center_size(corner, egui::vec2(handle_size, handle_size)),
                            0.0,
                            egui::Color32::WHITE,
                        );
                    }
                }
            }
            
            // Click to deselect when clicking empty area
            if canvas_response.clicked() {
                let clicked_on_element = ui_editor_state.elements.iter().any(|e| {
                    let ex = canvas_center.x + e.x * zoom;
                    let ey = canvas_center.y + e.y * zoom;
                    let rect = egui::Rect::from_center_size(egui::pos2(ex, ey), egui::vec2(e.width * zoom, e.height * zoom));
                    rect.contains(canvas_response.interact_pointer_pos().unwrap_or_default())
                });
                if !clicked_on_element {
                    ui_editor_state.selected_ui_element = None;
                }
            }
            
            // Helper to check if pos is on a resize handle
            let handle_size = 8.0;
            let check_resize_handle = |pos: egui::Pos2, elem_rect: egui::Rect| -> super::ui_editor::ResizeHandle {
                use super::ui_editor::ResizeHandle;
                let hs = handle_size;
                if egui::Rect::from_center_size(elem_rect.right_bottom(), egui::vec2(hs, hs)).contains(pos) {
                    return ResizeHandle::BottomRight;
                }
                if egui::Rect::from_center_size(elem_rect.left_top(), egui::vec2(hs, hs)).contains(pos) {
                    return ResizeHandle::TopLeft;
                }
                if egui::Rect::from_center_size(elem_rect.right_top(), egui::vec2(hs, hs)).contains(pos) {
                    return ResizeHandle::TopRight;
                }
                if egui::Rect::from_center_size(elem_rect.left_bottom(), egui::vec2(hs, hs)).contains(pos) {
                    return ResizeHandle::BottomLeft;
                }
                ResizeHandle::None
            };
            
            // Click to select element or start resize
            if canvas_response.clicked() || canvas_response.drag_started() {
                if let Some(pos) = canvas_response.interact_pointer_pos() {
                    // Check if clicking on resize handle of selected element
                    if let Some(selected_id) = ui_editor_state.selected_ui_element {
                        if let Some(element) = ui_editor_state.elements.iter().find(|e| e.id == selected_id) {
                            let ex = canvas_center.x + element.x * zoom;
                            let ey = canvas_center.y + element.y * zoom;
                            let rect = egui::Rect::from_center_size(egui::pos2(ex, ey), egui::vec2(element.width * zoom, element.height * zoom));
                            let handle = check_resize_handle(pos, rect);
                            if handle != super::ui_editor::ResizeHandle::None {
                                ui_editor_state.is_resizing = true;
                                ui_editor_state.resize_handle = handle;
                                ui_editor_state.drag_start_pos = [pos.x, pos.y];
                                ui_editor_state.drag_start_element_size = [element.width, element.height];
                                ui_editor_state.drag_start_element_pos = [element.x, element.y];
                            }
                        }
                    }
                    
                    // If not resizing, check for element selection
                    if !ui_editor_state.is_resizing {
                        for element in ui_editor_state.elements.iter().rev() {
                            let ex = canvas_center.x + element.x * zoom;
                            let ey = canvas_center.y + element.y * zoom;
                            let rect = egui::Rect::from_center_size(egui::pos2(ex, ey), egui::vec2(element.width * zoom, element.height * zoom));
                            if rect.contains(pos) {
                                ui_editor_state.selected_ui_element = Some(element.id);
                                ui_editor_state.is_dragging = true;
                                ui_editor_state.drag_start_pos = [pos.x, pos.y];
                                ui_editor_state.drag_start_element_pos = [element.x, element.y];
                                break;
                            }
                        }
                    }
                }
            }
            
            // Resize selected element
            if canvas_response.dragged() && ui_editor_state.is_resizing {
                if let Some(selected_id) = ui_editor_state.selected_ui_element {
                    if let Some(pos) = canvas_response.interact_pointer_pos() {
                        let dx = (pos.x - ui_editor_state.drag_start_pos[0]) / zoom;
                        let dy = (pos.y - ui_editor_state.drag_start_pos[1]) / zoom;
                        
                        if let Some(element) = ui_editor_state.elements.iter_mut().find(|e| e.id == selected_id) {
                            use super::ui_editor::ResizeHandle;
                            let mut new_w = ui_editor_state.drag_start_element_size[0];
                            let mut new_h = ui_editor_state.drag_start_element_size[1];
                            let mut new_x = ui_editor_state.drag_start_element_pos[0];
                            let mut new_y = ui_editor_state.drag_start_element_pos[1];
                            
                            match ui_editor_state.resize_handle {
                                ResizeHandle::BottomRight => {
                                    new_w += dx;
                                    new_h += dy;
                                }
                                ResizeHandle::TopLeft => {
                                    new_w -= dx;
                                    new_h -= dy;
                                    new_x += dx / 2.0;
                                    new_y += dy / 2.0;
                                }
                                ResizeHandle::TopRight => {
                                    new_w += dx;
                                    new_h -= dy;
                                    new_y += dy / 2.0;
                                }
                                ResizeHandle::BottomLeft => {
                                    new_w -= dx;
                                    new_h += dy;
                                    new_x += dx / 2.0;
                                }
                                _ => {}
                            }
                            
                            element.width = new_w.max(20.0);
                            element.height = new_h.max(20.0);
                            element.x = new_x;
                            element.y = new_y;
                            ui_editor_state.is_dirty = true;
                        }
                    }
                }
            }
            
            // Drag to move selected element (only if not resizing)
            if canvas_response.dragged() && ui_editor_state.is_dragging && !ui_editor_state.is_resizing {
                if let Some(selected_id) = ui_editor_state.selected_ui_element {
                    if let Some(pos) = canvas_response.interact_pointer_pos() {
                        let dx = (pos.x - ui_editor_state.drag_start_pos[0]) / zoom;
                        let dy = (pos.y - ui_editor_state.drag_start_pos[1]) / zoom;
                        
                        if let Some(element) = ui_editor_state.elements.iter_mut().find(|e| e.id == selected_id) {
                            let mut new_x = ui_editor_state.drag_start_element_pos[0] + dx;
                            let mut new_y = ui_editor_state.drag_start_element_pos[1] + dy;
                            
                            // Snap to grid
                            if ui_editor_state.snap_to_grid {
                                let gs = ui_editor_state.grid_size;
                                new_x = (new_x / gs).round() * gs;
                                new_y = (new_y / gs).round() * gs;
                            }
                            
                            element.x = new_x;
                            element.y = new_y;
                            ui_editor_state.is_dirty = true;
                        }
                    }
                }
            }
            
            // End drag/resize
            if canvas_response.drag_stopped() {
                ui_editor_state.is_dragging = false;
                ui_editor_state.is_resizing = false;
                ui_editor_state.resize_handle = super::ui_editor::ResizeHandle::None;
            }
            
            // Status bar
            let status_text = if let Some(id) = ui_editor_state.selected_ui_element {
                if let Some(elem) = ui_editor_state.elements.iter().find(|e| e.id == id) {
                    format!("X: {:.0}  Y: {:.0}  Selected: {}", elem.x, elem.y, elem.name)
                } else {
                    "Ready".to_string()
                }
            } else {
                format!("{} elements", ui_editor_state.elements.len())
            };
            
            painter.text(
                egui::pos2(canvas_rect.min.x + 10.0, canvas_rect.max.y - 10.0),
                egui::Align2::LEFT_BOTTOM,
                status_text,
                egui::FontId::proportional(11.0),
                egui::Color32::from_gray(120),
            );
        });
        
        // RIGHT PANEL: Properties
        ui.vertical(|ui| {
            ui.set_width(right_width);
            
            egui::Frame::none()
                .fill(egui::Color32::from_rgb(18, 20, 24))
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.set_width(right_width - 16.0);
                    ui.set_min_height(available.height());
                    
                    ui.label(egui::RichText::new("PROPERTIES").strong().color(egui::Color32::from_gray(180)));
                    ui.separator();
                    
                    if let Some(selected_id) = ui_editor_state.selected_ui_element {
                        if let Some(element) = ui_editor_state.elements.iter_mut().find(|e| e.id == selected_id) {
                            ui.label(egui::RichText::new(&element.name).strong());
                            ui.separator();
                            
                            // Transform section
                            ui.collapsing("📐 TRANSFORM", |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("X:");
                                    ui.add(egui::DragValue::new(&mut element.x).speed(1.0));
                                    ui.label("Y:");
                                    ui.add(egui::DragValue::new(&mut element.y).speed(1.0));
                                });
                                ui.horizontal(|ui| {
                                    ui.label("W:");
                                    ui.add(egui::DragValue::new(&mut element.width).speed(1.0).range(10.0..=1000.0));
                                    ui.label("H:");
                                    ui.add(egui::DragValue::new(&mut element.height).speed(1.0).range(10.0..=1000.0));
                                    if ui.button("⬜").on_hover_text("Make Square (W=H)").clicked() {
                                        let size = element.width.max(element.height);
                                        element.width = size;
                                        element.height = size;
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Anchors:");
                                    ui.add(egui::DragValue::new(&mut element.anchor[0]).speed(0.1).range(0.0..=1.0).prefix("X: "));
                                    ui.add(egui::DragValue::new(&mut element.anchor[1]).speed(0.1).range(0.0..=1.0).prefix("Y: "));
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Pivot:");
                                    ui.add(egui::DragValue::new(&mut element.pivot[0]).speed(0.1).range(0.0..=1.0).prefix("X: "));
                                    ui.add(egui::DragValue::new(&mut element.pivot[1]).speed(0.1).range(0.0..=1.0).prefix("Y: "));
                                });
                                ui.label("Presets:");
                                ui.horizontal(|ui| {
                                    if ui.small_button("↖").on_hover_text("Top-Left").clicked() { element.anchor = [0.0, 0.0]; element.pivot = [0.0, 0.0]; }
                                    if ui.small_button("⬆").on_hover_text("Top-Center").clicked() { element.anchor = [0.5, 0.0]; element.pivot = [0.5, 0.0]; }
                                    if ui.small_button("↗").on_hover_text("Top-Right").clicked() { element.anchor = [1.0, 0.0]; element.pivot = [1.0, 0.0]; }
                                });
                                ui.horizontal(|ui| {
                                    if ui.small_button("⬅").on_hover_text("Middle-Left").clicked() { element.anchor = [0.0, 0.5]; element.pivot = [0.0, 0.5]; }
                                    if ui.small_button("⏺").on_hover_text("Center").clicked() { element.anchor = [0.5, 0.5]; element.pivot = [0.5, 0.5]; }
                                    if ui.small_button("➡").on_hover_text("Middle-Right").clicked() { element.anchor = [1.0, 0.5]; element.pivot = [1.0, 0.5]; }
                                });
                                ui.horizontal(|ui| {
                                    if ui.small_button("↙").on_hover_text("Bottom-Left").clicked() { element.anchor = [0.0, 1.0]; element.pivot = [0.0, 1.0]; }
                                    if ui.small_button("⬇").on_hover_text("Bottom-Center").clicked() { element.anchor = [0.5, 1.0]; element.pivot = [0.5, 1.0]; }
                                    if ui.small_button("↘").on_hover_text("Bottom-Right").clicked() { element.anchor = [1.0, 1.0]; element.pivot = [1.0, 1.0]; }
                                });
                            });
                            
                            // Appearance section
                            ui.collapsing("🎨 APPEARANCE", |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Background:");
                                    let mut color = egui::Color32::from_rgba_unmultiplied(
                                        (element.bg_color[0] * 255.0) as u8,
                                        (element.bg_color[1] * 255.0) as u8,
                                        (element.bg_color[2] * 255.0) as u8,
                                        (element.bg_color[3] * 255.0) as u8,
                                    );
                                    if ui.color_edit_button_srgba(&mut color).changed() {
                                        element.bg_color = [
                                            color.r() as f32 / 255.0,
                                            color.g() as f32 / 255.0,
                                            color.b() as f32 / 255.0,
                                            color.a() as f32 / 255.0,
                                        ];
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Border Color:");
                                    let mut color = egui::Color32::from_rgba_unmultiplied(
                                        (element.border_color[0] * 255.0) as u8,
                                        (element.border_color[1] * 255.0) as u8,
                                        (element.border_color[2] * 255.0) as u8,
                                        (element.border_color[3] * 255.0) as u8,
                                    );
                                    if ui.color_edit_button_srgba(&mut color).changed() {
                                        element.border_color = [
                                            color.r() as f32 / 255.0,
                                            color.g() as f32 / 255.0,
                                            color.b() as f32 / 255.0,
                                            color.a() as f32 / 255.0,
                                        ];
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Corner Radius:");
                                    ui.add(egui::DragValue::new(&mut element.corner_radius).speed(0.5).range(0.0..=100.0));
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Border Width:");
                                    ui.add(egui::DragValue::new(&mut element.border_width).speed(0.1).range(0.0..=20.0));
                                });
                            });
                            
                            // Content section
                            ui.collapsing("📝 CONTENT", |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Name:");
                                    ui.text_edit_singleline(&mut element.name);
                                });
                                
                                let show_text = matches!(element.element_type,
                                    UIBuilderElementType::Label |
                                    UIBuilderElementType::Button |
                                    UIBuilderElementType::TextField |
                                    UIBuilderElementType::Checkbox |
                                    UIBuilderElementType::Toggle |
                                    UIBuilderElementType::Dropdown |
                                    UIBuilderElementType::Window |
                                    UIBuilderElementType::Icon |
                                    UIBuilderElementType::ImageButton
                                );
                                
                                if show_text {
                                    ui.horizontal(|ui| {
                                        ui.label("Text:");
                                        ui.text_edit_singleline(&mut element.text);
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Font Size:");
                                        ui.add(egui::DragValue::new(&mut element.font_size).speed(0.5).range(8.0..=72.0));
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Align:");
                                        use crate::game::ui_loader::TextAlign;
                                        ui.selectable_value(&mut element.text_align, TextAlign::Left, "Left");
                                        ui.selectable_value(&mut element.text_align, TextAlign::Center, "Center");
                                        ui.selectable_value(&mut element.text_align, TextAlign::Right, "Right");
                                    });
                                }
                            });
                            // Type Specific section
                            let show_type_specific = matches!(element.element_type,
                                UIBuilderElementType::Slider |
                                UIBuilderElementType::ProgressBar |
                                UIBuilderElementType::Image |
                                UIBuilderElementType::TextField |
                                UIBuilderElementType::Checkbox |
                                UIBuilderElementType::Toggle |
                                UIBuilderElementType::Button |
                                UIBuilderElementType::ImageButton |
                                UIBuilderElementType::Icon |
                                UIBuilderElementType::Dropdown
                            );
                            
                            if show_type_specific {
                                ui.collapsing("🔧 TYPE SPECIFIC", |ui| {
                                    match element.element_type {
                                        UIBuilderElementType::Slider | UIBuilderElementType::ProgressBar => {
                                            ui.horizontal(|ui| {
                                                ui.label("Value:");
                                                ui.add(egui::DragValue::new(&mut element.value).speed(1.0));
                                            });
                                            ui.horizontal(|ui| {
                                                ui.label("Min:");
                                                ui.add(egui::DragValue::new(&mut element.min_value).speed(1.0));
                                                ui.label("Max:");
                                                ui.add(egui::DragValue::new(&mut element.max_value).speed(1.0));
                                            });
                                        }
                                        UIBuilderElementType::Image => {
                                            ui.horizontal(|ui| {
                                                ui.label("Path:");
                                                ui.text_edit_singleline(&mut element.image_path);
                                            });
                                            if ui.button("📂").clicked() {
                                                if let Some(path) = rfd::FileDialog::new()
                                                    .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                                                    .pick_file() 
                                                {
                                                    let cwd = std::env::current_dir().unwrap_or_default();
                                                    let assets_dir = cwd.join("assets");
                                                    if let Ok(rel) = path.strip_prefix(&assets_dir) {
                                                        element.image_path = rel.to_string_lossy().to_string().replace("\\", "/");
                                                    } else {
                                                        // Copy to assets/ui if outside assets folder
                                                        let file_name = path.file_name().unwrap_or_default();
                                                        let target_dir = assets_dir.join("ui");
                                                        if !target_dir.exists() {
                                                            let _ = std::fs::create_dir_all(&target_dir);
                                                        }
                                                        let target_path = target_dir.join(file_name);
                                                        if let Ok(_) = std::fs::copy(&path, &target_path) {
                                                            element.image_path = format!("ui/{}", file_name.to_string_lossy());
                                                        } else if let Some(name) = path.file_name() {
                                                            element.image_path = name.to_string_lossy().to_string();
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        UIBuilderElementType::ImageButton => {
                                            ui.horizontal(|ui| {
                                                ui.label("Image Path:");
                                                ui.text_edit_singleline(&mut element.image_path);
                                            });
                                            if ui.button("📂 Browse Image").clicked() {
                                                if let Some(path) = rfd::FileDialog::new()
                                                    .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                                                    .pick_file() 
                                                {
                                                    let cwd = std::env::current_dir().unwrap_or_default();
                                                    let assets_dir = cwd.join("assets");
                                                    if let Ok(rel) = path.strip_prefix(&assets_dir) {
                                                        element.image_path = rel.to_string_lossy().to_string().replace("\\", "/");
                                                    } else {
                                                        // Copy to assets/ui if outside assets folder
                                                        let file_name = path.file_name().unwrap_or_default();
                                                        let target_dir = assets_dir.join("ui");
                                                        if !target_dir.exists() {
                                                            let _ = std::fs::create_dir_all(&target_dir);
                                                        }
                                                        let target_path = target_dir.join(file_name);
                                                        if let Ok(_) = std::fs::copy(&path, &target_path) {
                                                            element.image_path = format!("ui/{}", file_name.to_string_lossy());
                                                        } else if let Some(name) = path.file_name() {
                                                            element.image_path = name.to_string_lossy().to_string();
                                                        }
                                                    }
                                                }
                                            }
                                            
                                            ui.horizontal(|ui| {
                                                ui.label("Hover Color:");
                                                let mut color = egui::Color32::from_rgba_unmultiplied(
                                                    (element.hover_color[0] * 255.0) as u8,
                                                    (element.hover_color[1] * 255.0) as u8,
                                                    (element.hover_color[2] * 255.0) as u8,
                                                    (element.hover_color[3] * 255.0) as u8,
                                                );
                                                if ui.color_edit_button_srgba(&mut color).changed() {
                                                    element.hover_color = [
                                                        color.r() as f32 / 255.0,
                                                        color.g() as f32 / 255.0,
                                                        color.b() as f32 / 255.0,
                                                        color.a() as f32 / 255.0,
                                                    ];
                                                }
                                            });
                                        }
                                        UIBuilderElementType::Icon => {
                                            ui.horizontal(|ui| {
                                                ui.label("Icon Path:");
                                                ui.text_edit_singleline(&mut element.image_path);
                                            });
                                            if ui.button("📂 Browse Icon").clicked() {
                                                if let Some(path) = rfd::FileDialog::new()
                                                    .add_filter("Images", &["png", "jpg", "jpeg", "webp", "ico"])
                                                    .pick_file() 
                                                {
                                                    let cwd = std::env::current_dir().unwrap_or_default();
                                                    let assets_dir = cwd.join("assets");
                                                    if let Ok(rel) = path.strip_prefix(&assets_dir) {
                                                        element.image_path = rel.to_string_lossy().to_string().replace("\\", "/");
                                                    } else {
                                                        // Copy to assets/ui if outside assets folder
                                                        let file_name = path.file_name().unwrap_or_default();
                                                        let target_dir = assets_dir.join("ui");
                                                        if !target_dir.exists() {
                                                            let _ = std::fs::create_dir_all(&target_dir);
                                                        }
                                                        let target_path = target_dir.join(file_name);
                                                        if let Ok(_) = std::fs::copy(&path, &target_path) {
                                                            element.image_path = format!("ui/{}", file_name.to_string_lossy());
                                                        } else if let Some(name) = path.file_name() {
                                                            element.image_path = name.to_string_lossy().to_string();
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        UIBuilderElementType::TextField => {
                                            ui.horizontal(|ui| {
                                                ui.label("Placeholder:");
                                                ui.text_edit_singleline(&mut element.placeholder);
                                            });
                                            ui.horizontal(|ui| {
                                                ui.label("Max Length:");
                                                ui.add(egui::DragValue::new(&mut element.max_length).speed(1.0));
                                            });
                                        }
                                        UIBuilderElementType::Checkbox | UIBuilderElementType::Toggle => {
                                            ui.horizontal(|ui| {
                                                ui.label("Checked:");
                                                ui.checkbox(&mut element.checked, "");
                                            });
                                        }
                                        UIBuilderElementType::Button => {
                                            ui.horizontal(|ui| {
                                                ui.label("Hover Color:");
                                                let mut color = egui::Color32::from_rgba_unmultiplied(
                                                    (element.hover_color[0] * 255.0) as u8,
                                                    (element.hover_color[1] * 255.0) as u8,
                                                    (element.hover_color[2] * 255.0) as u8,
                                                    (element.hover_color[3] * 255.0) as u8,
                                                );
                                                if ui.color_edit_button_srgba(&mut color).changed() {
                                                    element.hover_color = [
                                                        color.r() as f32 / 255.0,
                                                        color.g() as f32 / 255.0,
                                                        color.b() as f32 / 255.0,
                                                        color.a() as f32 / 255.0,
                                                    ];
                                                }
                                            });
                                        }
                                        UIBuilderElementType::Dropdown => {
                                            ui.label("Options (one per line):");
                                            let mut options_text = element.dropdown_options.join("\n");
                                            if ui.add(egui::TextEdit::multiline(&mut options_text)).changed() {
                                                element.dropdown_options = options_text.lines().map(|s| s.to_string()).collect();
                                            }
                                        }
                                        _ => {}
                                    }
                                });
                            }
                            
                            let is_interactive = matches!(element.element_type,
                                UIBuilderElementType::Button |
                                UIBuilderElementType::Checkbox |
                                UIBuilderElementType::Toggle |
                                UIBuilderElementType::Slider |
                                UIBuilderElementType::TextField |
                                UIBuilderElementType::Dropdown
                            );
                            
                            if is_interactive {
                                ui.collapsing("⚡ EVENTS", |ui| {
                                    ui.label(egui::RichText::new("Script function names:").color(egui::Color32::from_gray(150)));
                                    ui.horizontal(|ui| {
                                        ui.label("onClick:");
                                        ui.text_edit_singleline(&mut element.on_click);
                                        egui::ComboBox::from_id_source("on_click_combo")
                                            .selected_text("Select...")
                                            .show_ui(ui, |ui| {
                                                for script in &script_registry.scripts {
                                                    if script.script_type == crate::editor::ScriptType::Python {
                                                        ui.label(egui::RichText::new(&script.name).strong());
                                                        for line in script.python_code.lines() {
                                                            if line.trim().starts_with("def ") {
                                                                let func_name = line.trim().trim_start_matches("def ").split('(').next().unwrap_or("");
                                                                if !func_name.starts_with('_') {
                                                                    if ui.selectable_label(element.on_click == func_name, format!("  ƒ {}", func_name)).clicked() {
                                                                        element.on_click = func_name.to_string();
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            });
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("onHover:");
                                        ui.text_edit_singleline(&mut element.on_hover);
                                        egui::ComboBox::from_id_source("on_hover_combo")
                                            .selected_text("Select...")
                                            .show_ui(ui, |ui| {
                                                for script in &script_registry.scripts {
                                                    if script.script_type == crate::editor::ScriptType::Python {
                                                        ui.label(egui::RichText::new(&script.name).strong());
                                                        for line in script.python_code.lines() {
                                                            if line.trim().starts_with("def ") {
                                                                let func_name = line.trim().trim_start_matches("def ").split('(').next().unwrap_or("");
                                                                if !func_name.starts_with('_') {
                                                                    if ui.selectable_label(element.on_hover == func_name, format!("  ƒ {}", func_name)).clicked() {
                                                                        element.on_hover = func_name.to_string();
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            });
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("onFocus:");
                                        ui.text_edit_singleline(&mut element.on_focus);
                                    });
                                });
                            }
                            
                            // Advanced section
                            ui.collapsing("⚙️ ADVANCED", |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Visible:");
                                    ui.checkbox(&mut element.visible, "");
                                    ui.label("Z-Order:");
                                    ui.add(egui::DragValue::new(&mut element.z_order).speed(1.0));
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Opacity:");
                                    ui.add(egui::DragValue::new(&mut element.opacity).speed(0.05).range(0.0..=1.0));
                                });
                            });
                        }
                    } else {
                        ui.label("Select a UI element to edit its properties");
                        ui.add_space(16.0);
                        ui.label(egui::RichText::new("Tip: Click buttons in\nTOOLBOX to add elements").color(egui::Color32::from_gray(100)));
                    }
                });
        });
    });
    
    // Process element creation
    if let Some(elem_type) = element_to_create {
        let id = ui_editor_state.next_element_id;
        ui_editor_state.next_element_id += 1;
        
        let name = format!("{:?}_{}", elem_type, id);
        let mut element = UIBuilderElement::new(id, elem_type, &name);
        element.x = (id as f32 * 20.0) % 100.0 - 50.0;
        element.y = (id as f32 * 15.0) % 80.0 - 40.0;
        
        ui_editor_state.elements.push(element);
        ui_editor_state.selected_ui_element = Some(id);
        ui_editor_state.is_dirty = true;
    }
    
    // Process element deletion
    if let Some(id) = element_to_delete {
        ui_editor_state.elements.retain(|e| e.id != id);
        if ui_editor_state.selected_ui_element == Some(id) {
            ui_editor_state.selected_ui_element = None;
        }
        ui_editor_state.is_dirty = true;
    }
}
