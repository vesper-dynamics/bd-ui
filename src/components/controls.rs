//! Themed buttons, choices, sliders and anchored popups.
use crate::{Canvas, Frame, Rect, Role, State, center};

impl Canvas {
    /// Button with keyboard and pointer state.
    pub fn button(&mut self, a: Rect, label: &str, state: State) {
        self.label(a, &format!("[ {label} ]"), state.role(Role::Raised))
    }
    /// Exclusive choice indicator.
    pub fn radio(&mut self, a: Rect, label: &str, checked: bool, state: State) {
        self.label(
            a,
            &format!("({}) {label}", if checked { '*' } else { ' ' }),
            state.role(Role::Body),
        )
    }
    /// Slider track and thumb. The host decides when to apply changes.
    pub fn slider(&mut self, a: Rect, value: u64, max: u64, state: State) {
        let a = a.intersection(self.area());
        if a.is_empty() {
            return;
        }
        let n = (u128::from(value.min(max)) * u128::from(a.width - 1) / u128::from(max.max(1)))
            as usize;
        self.label(a, &"-".repeat(a.width.into()), Role::Grid);
        self.text(
            usize::from(a.x) + n,
            a.y.into(),
            1,
            "O",
            state.role(Role::Active),
        );
    }
    /// Anchored menu below the trigger, flipped above when it fits better.
    pub fn popup(&mut self, anchor: Rect, width: u16, height: u16, title: &str) -> Rect {
        let area = self.area();
        let mut r = center(area, width, height);
        r.x = anchor.x.min(area.right() - r.width);
        r.y = if area.bottom().saturating_sub(anchor.bottom()) >= r.height {
            anchor.bottom()
        } else {
            anchor
                .y
                .saturating_sub(r.height)
                .min(area.bottom() - r.height)
        };
        self.clear(r);
        self.frame(
            r,
            Frame {
                active: true,
                ..Frame::new(title)
            },
        )
    }
}
