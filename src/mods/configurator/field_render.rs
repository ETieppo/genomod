use crate::core::theme;
use crate::core::widgets::badge::badge;
use crate::core::widgets::text_input::text_input;
use crate::core::widgets::toggle_switch::toggle_switch;
use crate::mods::configurator::config_field_props::ConfigFieldProps;
use crate::mods::configurator::enums::setting_type_enum::SettingTypeEnum;
use crate::mods::configurator::enums::setting_value_enum::SettingValueEnum;
use crate::mods::configurator::text::humanize_identifier;
use eframe::egui::{self, RichText, Ui};
use egui_phosphor::regular as icon;

const EDITOR_WIDTH_RATIO: f32 = 0.42;
const MAX_EDITOR_WIDTH: f32 = 380.0;
const MAX_SLIDER_STEPS: i64 = 100_000;
const CHOICE_POPUP_HEIGHT: f32 = 320.0;
const FLOAT_DRAG_SPEED: f64 = 0.01;
const FLOAT_DECIMALS: usize = 4;

pub fn render_field(ui: &mut Ui, field_index: usize, field: &mut ConfigFieldProps) {
    theme::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let editor_width = (ui.available_width() * EDITOR_WIDTH_RATIO).min(MAX_EDITOR_WIDTH);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width(ui.available_width() - editor_width - ui.spacing().item_spacing.x);
                render_field_label(ui, field);
            });
            ui.allocate_ui_with_layout(
                egui::vec2(editor_width, ui.available_height()),
                egui::Layout::top_down(egui::Align::Max),
                |ui| {
                    ui.push_id(field_index, |ui| {
                        render_editor(ui, &field.setting_type, &mut field.current)
                    });
                    if field.differs_from_default() {
                        let default_text = field
                            .default_value
                            .as_ref()
                            .map(SettingValueEnum::to_config_string)
                            .unwrap_or_default();
                        if ui
                            .small_button(theme::icon_label(
                                icon::ARROW_COUNTER_CLOCKWISE,
                                "Reset to default",
                            ))
                            .on_hover_text(format!("Default: {default_text}"))
                            .clicked()
                        {
                            field.reset_to_default();
                        }
                    }
                },
            );
        });
    });
}

fn render_field_label(ui: &mut Ui, field: &ConfigFieldProps) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(humanize_identifier(&field.key))
                .strong()
                .size(15.0),
        );
        badge(ui, field.setting_type.label(), theme::ACCENT);
        if field.is_dirty() {
            badge(ui, "MODIFIED", theme::WARNING);
        }
        if field.has_unrecognized_value {
            badge(ui, "UNRECOGNIZED VALUE", theme::DANGER);
        }
    });
    ui.label(
        RichText::new(format!("{} · {}", field.key, field.type_name))
            .monospace()
            .small()
            .color(theme::TEXT_MUTED),
    );
    if !field.description.is_empty() {
        ui.label(RichText::new(&field.description).color(theme::TEXT_MUTED));
    }
}

fn render_editor(ui: &mut Ui, setting_type: &SettingTypeEnum, value: &mut SettingValueEnum) {
    let width = ui.available_width();
    match (setting_type, value) {
        (SettingTypeEnum::Boolean, SettingValueEnum::Boolean(on)) => {
            ui.allocate_ui_with_layout(
                egui::vec2(width, theme::CONTROL_HEIGHT),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    toggle_switch(ui, on);
                    ui.label(if *on { "On" } else { "Off" });
                },
            );
        }
        (SettingTypeEnum::Integer { min, max, bounded }, SettingValueEnum::Integer(number)) => {
            if *bounded && max.saturating_sub(*min) <= MAX_SLIDER_STEPS {
                ui.spacing_mut().slider_width = width - 80.0;
                ui.add(egui::Slider::new(number, *min..=*max));
            } else {
                ui.add(egui::DragValue::new(number).range(*min..=*max).speed(1));
            }
        }
        (SettingTypeEnum::Float { min, max, bounded }, SettingValueEnum::Float(number)) => {
            if *bounded {
                ui.spacing_mut().slider_width = width - 80.0;
                ui.add(egui::Slider::new(number, *min..=*max).max_decimals(FLOAT_DECIMALS));
            } else {
                ui.add(
                    egui::DragValue::new(number)
                        .speed(FLOAT_DRAG_SPEED)
                        .max_decimals(FLOAT_DECIMALS),
                );
            }
        }
        (SettingTypeEnum::Choice(options), SettingValueEnum::Choice(selected)) => {
            egui::ComboBox::from_id_salt("choice")
                .selected_text(selected.as_str())
                .width(width)
                .height(CHOICE_POPUP_HEIGHT)
                .show_ui(ui, |ui| {
                    for option in options {
                        ui.selectable_value(selected, option.clone(), option.as_str());
                    }
                });
        }
        (SettingTypeEnum::Flags(options), SettingValueEnum::Flags(selected)) => {
            ui.horizontal_wrapped(|ui| {
                for option in options {
                    let is_selected = selected.contains(option);
                    if ui.selectable_label(is_selected, option.as_str()).clicked() {
                        toggle_flag(options, selected, option, is_selected);
                    }
                }
            });
        }
        (_, SettingValueEnum::Text(text)) => {
            text_input(ui, text, "", egui::TextStyle::Monospace, width);
        }
        _ => {
            ui.label(RichText::new("Unsupported value").color(theme::DANGER));
        }
    }
}

fn toggle_flag(options: &[String], selected: &mut Vec<String>, option: &str, is_selected: bool) {
    if is_selected {
        selected.retain(|flag| flag != option);
    } else {
        selected.push(option.to_owned());
    }
    selected.sort_by_key(|flag| options.iter().position(|candidate| candidate == flag));
}
