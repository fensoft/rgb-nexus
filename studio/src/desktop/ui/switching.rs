use super::*;
use automation::Action;

impl App {
    pub(super) fn step_effect(&mut self, previous: bool) {
        let mut s = self.shared.lock().unwrap();
        let ids = self.ids(&s.p);
        if ids.is_empty() {
            return;
        }
        let step = if previous { ids.len() - 1 } else { 1 };
        let next = ids
            .iter()
            .position(|&i| self.selected_id(&s.p, i))
            .map_or(if previous { ids.len() - 1 } else { 0 }, |i| {
                (i + step) % ids.len()
            });
        self.choose(&mut s.p, ids[next]);
        if s.p.solo {
            self.layers.close();
            self.palette = Default::default();
            self.layer_settings = false;
            self.hover = -1;
        }
        self.page = next / self.layout.count();
        s.paused = false;
    }

    // A plug-in can be uninstalled while a profile or its other mode is inactive.
    pub(super) fn fallback_missing_base(&self, p: &mut Profile) -> bool {
        if p.mode != 2 || self.market.rows.iter().any(|r| r.installed_as(&p.script)) {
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
}
