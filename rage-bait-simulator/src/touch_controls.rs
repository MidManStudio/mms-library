// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/rage-bait-simulator.md, section "touch_controls.rs"
// ============================================================================
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TouchPoint {
    pub id: i32,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ControlFrame {
    pub move_axis: (f32, f32),
    pub look_delta: (f32, f32),
    pub action_pressed: bool,
    pub stick_origin: Option<(f32, f32)>,
    pub stick_knob: Option<(f32, f32)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum TouchRole {
    #[default]
    Unassigned,
    Move,
    Look,
    Action,
}

#[derive(Clone, Copy, Debug, Default)]
struct Finger {
    id: i32,
    role: TouchRole,
    previous: (f32, f32),
}

#[derive(Debug, Default)]
pub(crate) struct TouchControls {
    fingers: Vec<Finger>,
    move_anchor: Option<(f32, f32)>,
    move_axis: (f32, f32),
}

impl TouchControls {
    pub fn update(
        &mut self,
        touches: &[TouchPoint],
        width: f32,
        height: f32,
        frame_time: f32,
    ) -> ControlFrame {
        self.fingers
            .retain(|finger| touches.iter().any(|touch| touch.id == finger.id));

        let mut output = ControlFrame::default();
        let scale = (height / 720.0).clamp(0.65, 1.8);
        let action_center = (width - 108.0 * scale, height - 116.0 * scale);
        let action_radius = 58.0 * scale;

        for touch in touches {
            if self.fingers.iter().any(|finger| finger.id == touch.id) {
                continue;
            }

            let role = if touch.x < width * 0.5
                && !self
                    .fingers
                    .iter()
                    .any(|finger| finger.role == TouchRole::Move)
            {
                self.move_anchor = Some((touch.x, touch.y));
                TouchRole::Move
            } else if distance((touch.x, touch.y), action_center) <= action_radius
                && !self
                    .fingers
                    .iter()
                    .any(|finger| finger.role == TouchRole::Action)
            {
                output.action_pressed = true;
                TouchRole::Action
            } else if touch.x >= width * 0.5
                && !self
                    .fingers
                    .iter()
                    .any(|finger| finger.role == TouchRole::Look)
            {
                TouchRole::Look
            } else {
                TouchRole::Unassigned
            };

            self.fingers.push(Finger {
                id: touch.id,
                role,
                previous: (touch.x, touch.y),
            });
        }

        let stick_radius = 72.0 * scale;
        let mut target_move = (0.0, 0.0);
        for touch in touches {
            let Some(finger) = self.fingers.iter_mut().find(|finger| finger.id == touch.id) else {
                continue;
            };
            match finger.role {
                TouchRole::Move => {
                    if let Some(anchor) = self.move_anchor {
                        let offset = (touch.x - anchor.0, touch.y - anchor.1);
                        let length = distance(offset, (0.0, 0.0));
                        if length > stick_radius * 0.12 {
                            let magnitude = ((length / stick_radius - 0.12) / 0.88).clamp(0.0, 1.0);
                            target_move =
                                (offset.0 / length * magnitude, offset.1 / length * magnitude);
                        }
                        output.stick_origin = Some(anchor);
                        output.stick_knob = Some((
                            anchor.0 + offset.0.clamp(-stick_radius, stick_radius),
                            anchor.1 + offset.1.clamp(-stick_radius, stick_radius),
                        ));
                    }
                }
                TouchRole::Look => {
                    output.look_delta.0 += touch.x - finger.previous.0;
                    output.look_delta.1 += touch.y - finger.previous.1;
                }
                TouchRole::Action | TouchRole::Unassigned => {}
            }
            finger.previous = (touch.x, touch.y);
        }

        let smoothing = (12.0 * frame_time.max(0.0)).clamp(0.0, 1.0);
        self.move_axis.0 += (target_move.0 - self.move_axis.0) * smoothing;
        self.move_axis.1 += (target_move.1 - self.move_axis.1) * smoothing;
        output.move_axis = self.move_axis;

        if !self
            .fingers
            .iter()
            .any(|finger| finger.role == TouchRole::Move)
        {
            self.move_anchor = None;
        }
        output
    }
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::{TouchControls, TouchPoint};

    #[test]
    fn left_touch_starts_a_floating_stick_and_moves_in_two_dimensions() {
        let mut controls = TouchControls::default();
        controls.update(
            &[TouchPoint {
                id: 1,
                x: 120.0,
                y: 500.0,
            }],
            1280.0,
            720.0,
            1.0 / 60.0,
        );
        let frame = controls.update(
            &[TouchPoint {
                id: 1,
                x: 180.0,
                y: 440.0,
            }],
            1280.0,
            720.0,
            1.0 / 60.0,
        );

        assert!(frame.move_axis.0 > 0.0);
        assert!(frame.move_axis.1 < 0.0);
        assert!(frame.stick_origin.is_some());
    }

    #[test]
    fn right_drag_controls_camera_and_action_button_is_contextual() {
        let mut controls = TouchControls::default();
        controls.update(
            &[TouchPoint {
                id: 2,
                x: 800.0,
                y: 200.0,
            }],
            1280.0,
            720.0,
            1.0 / 60.0,
        );
        let look = controls.update(
            &[TouchPoint {
                id: 2,
                x: 840.0,
                y: 210.0,
            }],
            1280.0,
            720.0,
            1.0 / 60.0,
        );
        assert_eq!(look.look_delta, (40.0, 10.0));

        let action = controls.update(
            &[TouchPoint {
                id: 3,
                x: 1172.0,
                y: 604.0,
            }],
            1280.0,
            720.0,
            1.0 / 60.0,
        );
        assert!(action.action_pressed);
    }
}
