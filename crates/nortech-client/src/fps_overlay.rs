use core::time::Duration;

use bevy::prelude::*;
use bevy_diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy_time::common_conditions::on_timer;

pub const FPS_OVERLAY_ZINDEX: i32 = i32::MAX - 32;

const MIN_SAFE_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Default)]
pub struct FpsOverlayPlugin {
    pub config: FpsOverlayConfig,
}

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub enum FpsOverlaySystems {
    Customize,
    UpdateText,
}

impl Plugin for FpsOverlayPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FrameTimeDiagnosticsPlugin>() {
            app.add_plugins(FrameTimeDiagnosticsPlugin::default());
        }

        if self.config.refresh_interval < MIN_SAFE_INTERVAL {
            eprintln!(
                "Low refresh interval ({:?}) may degrade performance. \
                Min recommended: {:?}.",
                self.config.refresh_interval, MIN_SAFE_INTERVAL
            );
        }

        app.insert_resource(self.config.clone())
            .configure_sets(
                Update,
                FpsOverlaySystems::Customize
                    .before(FpsOverlaySystems::UpdateText),
            )
            .add_systems(Startup, setup)
            .add_systems(
                Update,
                (
                    (toggle_display, customize_overlay)
                        .run_if(resource_changed::<FpsOverlayConfig>)
                        .in_set(FpsOverlaySystems::Customize),
                    update_text
                        .run_if(on_timer(self.config.refresh_interval))
                        .in_set(FpsOverlaySystems::UpdateText),
                ),
            );
    }
}

#[derive(Resource, Clone, Reflect)]
pub struct FpsOverlayConfig {
    pub text_config: TextFont,
    pub text_color: Color,
    pub enabled: bool,
    pub refresh_interval: Duration,
}

impl Default for FpsOverlayConfig {
    fn default() -> Self {
        FpsOverlayConfig {
            text_config: TextFont::from_font_size(32.),
            text_color: Color::WHITE,
            enabled: true,
            refresh_interval: Duration::from_millis(100),
        }
    }
}

#[derive(Component)]
struct FpsText;

fn setup(mut commands: Commands, overlay_config: Res<FpsOverlayConfig>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                ..Default::default()
            },
            GlobalZIndex(FPS_OVERLAY_ZINDEX),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("FPS: "),
                overlay_config.text_config.clone(),
                TextColor(overlay_config.text_color),
                FpsText,
                Pickable::IGNORE,
            ))
            .with_child((
                TextSpan::default(),
                overlay_config.text_config.clone(),
            ));

            {
                let font_size = 20.;
                p.spawn((
                    Node {
                        width: Val::Px(font_size),
                        height: Val::Px(font_size),
                        display: Display::None,
                        ..Default::default()
                    },
                    Pickable::IGNORE,
                ));
            }
        });
}

fn update_text(
    diagnostic: Res<DiagnosticsStore>,
    query: Query<Entity, With<FpsText>>,
    mut writer: TextUiWriter,
) {
    if let Ok(entity) = query.single()
        && let Some(fps) = diagnostic.get(&FrameTimeDiagnosticsPlugin::FPS)
        && let Some(value) = fps.smoothed()
    {
        *writer.text(entity, 1) = format!("{value:.0}");
    }
}

fn customize_overlay(
    overlay_config: Res<FpsOverlayConfig>,
    query: Query<Entity, With<FpsText>>,
    mut writer: TextUiWriter,
) {
    for entity in &query {
        writer.for_each_font(entity, |mut font| {
            *font = overlay_config.text_config.clone();
        });
        writer.for_each_color(entity, |mut color| {
            color.0 = overlay_config.text_color
        });
    }
}

fn toggle_display(
    overlay_config: Res<FpsOverlayConfig>,
    mut text_node: Single<
        (&mut Node, &ComputedUiRenderTargetInfo),
        With<FpsText>,
    >,
) {
    if overlay_config.enabled {
        text_node.0.display = Display::DEFAULT;
    } else {
        text_node.0.display = Display::None;
    }
}
