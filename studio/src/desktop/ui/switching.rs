use super::*;
use automation::Action;

impl App {
    // A plug-in can be uninstalled while a profile or its other mode is inactive.
    pub(super) fn fallback_missing_base(&self, p: &mut Profile) -> bool {
        if p.mode != 2
            || self
                .market
                .rows
                .iter()
                .any(|r| r.variants().any(|v| v.local.as_ref() == Some(&p.script)))
        {
            return false;
        }
        p.mode = 0;
        p.script.clear();
        true
    }

    fn apply_rule(&mut self, request: Option<&str>, force: bool) {
        let switched = {
            let mut s = self.shared.lock().unwrap();
            let changed = self.automation.resolve(&mut s, request, force);
            if changed && self.fallback_missing_base(&mut s.p) {
                self.automation.remember(&s.p);
            }
            changed
        };
        if switched {
            self.reset_lighting_editor();
        }
    }

    pub(super) fn automate(&mut self, action: Action) {
        let p = self.shared.lock().unwrap().p.clone();
        self.automate_from(action, &p);
    }

    pub(super) fn automate_from(&mut self, action: Action, p: &Profile) {
        let force = matches!(action, Action::Use(_) | Action::Auto);
        match self.automation.change(action, p) {
            Ok(request) => {
                self.automation.message.clear();
                self.apply_rule(request.as_deref(), force);
            }
            Err(e) => self.automation.message = e,
        }
    }

    pub(super) fn tick_automation(&mut self) {
        let a = &mut self.automation;
        if !a.live
            || a.last_poll
                .is_some_and(|t| t.elapsed() < Duration::from_millis(500))
        {
            return;
        }
        a.last_poll = Some(Instant::now());
        a.minute = crate::platform::local_minute();
        if self.tab == 6 || !a.config.apps.is_empty() {
            a.observe_app(crate::platform::foreground_app());
        }
        self.apply_rule(None, false);
    }

    pub(super) fn change_brightness(&mut self, step: i32) {
        {
            let mut state = self.shared.lock().unwrap();
            state.p.level = (state.p.level + step).clamp(0, 100);
        }
        self.automation.manual = true;
        self.save();
    }
}
