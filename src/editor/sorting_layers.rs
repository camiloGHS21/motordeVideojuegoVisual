use crate::editor::EditorState;
use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortingLayer {
    pub id: usize,
    pub name: String,
    pub order: i32,
}

#[derive(Resource, Clone, Debug)]
pub struct SortingLayers {
    pub layers: Vec<SortingLayer>,
    pub next_id: usize,
}

impl Default for SortingLayers {
    fn default() -> Self {
        Self {
            layers: vec![SortingLayer {
                id: 0,
                name: "Default".to_string(),
                order: 0,
            }],
            next_id: 1,
        }
    }
}

pub fn sorting_layer_editor_ui(
    mut contexts: EguiContexts,
    mut sorting_layers: ResMut<SortingLayers>,
    mut editor_state: ResMut<EditorState>,
) {
    if !editor_state.show_sorting_layer_editor {
        return;
    }

    let ctx = contexts.ctx_mut();
    let mut open = true;
    egui::Window::new("Sorting Layers")
        .open(&mut open)
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("➕ Add Layer").clicked() {
                    let id = sorting_layers.next_id;
                    sorting_layers.next_id += 1;
                    let order = sorting_layers.layers.len() as i32;
                    sorting_layers.layers.push(SortingLayer {
                        id,
                        name: format!("Layer {}", id),
                        order,
                    });
                }
            });

            ui.separator();

            let mut layers_to_remove = Vec::new();
            let mut layers = sorting_layers.layers.clone();
            // Sort by order for display
            layers.sort_by_key(|l| l.order);

            egui::ScrollArea::vertical().show(ui, |ui| {
                for (index, layer) in layers.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}.", index));
                        ui.text_edit_singleline(&mut layer.name);
                        ui.add(egui::DragValue::new(&mut layer.order));

                        if layer.name != "Default" {
                            if ui.button("🗑").clicked() {
                                layers_to_remove.push(layer.id);
                            }
                        }
                    });
                }
            });

            // Apply changes back to resource
            for layer in layers.iter() {
                if let Some(original) = sorting_layers.layers.iter_mut().find(|l| l.id == layer.id)
                {
                    original.name = layer.name.clone();
                    original.order = layer.order;
                }
            }

            // Remove deleted layers
            sorting_layers
                .layers
                .retain(|l| !layers_to_remove.contains(&l.id));
        });

    editor_state.show_sorting_layer_editor = open;
}
