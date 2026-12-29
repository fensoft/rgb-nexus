use super::*;
mod browser;
mod catalog;
mod images;
mod protocol;
use catalog::Model;
use images::Image;
use std::sync::mpsc::{self, Receiver};

enum Request {
    Backup,
    Install(Image),
}

struct Job {
    updates: Receiver<(u8, &'static str)>,
    failures: Receiver<String>,
    decision: mpsc::Sender<bool>,
    worker: thread::JoinHandle<Result<String, String>>,
}

#[derive(Default)]
pub(super) struct Manager {
    pub open: bool,
    browser: browser::Browser,
    model: Option<&'static Model>,
    download: Option<thread::JoinHandle<Result<Image, String>>>,
    review: Option<Request>,
    confirmed: bool,
    job: Option<Job>,
    progress: (u8, &'static str),
    result: Option<Result<String, String>>,
    smk: bool,
    stock: bool,
    recovery: Option<String>,
    restored: bool,
}

// Normal shutdown must never detach an active flash thread. It does not need
// the event loop to finish, including when a user quits Studio from its tray.
impl Drop for Manager {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            drop(job.decision);
            let _ = job.worker.join();
        }
    }
}

impl Manager {
    fn release_tag(&self) -> Option<&'static str> {
        let model = self.model?;
        if let Some(Request::Install(image)) = &self.review {
            if model.oem == Some(image.hash.as_str()) {
                return Some("original");
            }
            return model.release?.tag_for(&image.hash);
        }
        if model.release.is_some() {
            Some(self.browser.provider().firmware_tag)
        } else {
            model.oem.map(|_| "original")
        }
    }

    fn github_link(&self, width: i32, x: i32, y: i32) -> Option<String> {
        if self.running() || !hit(x, y, width - 164, 83, 124) {
            return None;
        }
        let tag = self.release_tag()?;
        Some(format!(
            "{}/releases/tag/{tag}",
            self.browser.provider().repository
        ))
    }

    fn inventory(&mut self) {
        let Some(model) = self.model else {
            return;
        };
        let dir = model.directory();
        let cached = |hash: &str| images::cached(model, &dir, hash).is_some();
        self.smk = model.release.is_some_and(|r| cached(r.hash));
        self.stock = model.oem.is_some_and(cached);
    }
    pub(super) fn show(&mut self) {
        if self.running() {
            return;
        }
        *self = Self::default();
        self.open = true;
    }
    pub(super) fn running(&self) -> bool {
        self.job.is_some() || self.download.is_some()
    }
    pub(super) fn dismiss(&mut self) {
        if self.running() {
            return;
        }
        self.confirmed = false;
        if self.review.take().is_none() {
            self.open = self.model.take().is_some();
            self.result = None;
        }
    }
    pub(super) fn poll(&mut self) {
        if self.download.as_ref().is_some_and(|d| d.is_finished()) {
            let result = self
                .download
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err("Téléchargement impossible".into()));
            self.inventory();
            match result {
                Ok(image) => self.review = Some(Request::Install(image)),
                Err(e) => self.result = Some(Err(e)),
            }
        }
        let Some(job) = self.job.as_ref() else { return };
        if let Some(msg) = job.updates.try_iter().last() {
            self.progress = msg;
        }
        if let Ok(reason) = job.failures.try_recv() {
            self.recovery = Some(reason);
        }
        if job.worker.is_finished() {
            let job = self.job.take().unwrap();
            self.result = Some(
                job.worker
                    .join()
                    .unwrap_or_else(|_| Err("Opération interrompue".into())),
            );
            self.inventory();
        }
    }
    fn begin(&mut self, shared: Shared) {
        if self.running() || !self.confirmed {
            return;
        }
        if cfg!(test) || std::env::args_os().any(|a| a == "--self-test" || a == "--smoke-window") {
            return;
        }
        let Some(model) = self.model else {
            return;
        };
        let Some(request) = self.review.take() else {
            return;
        };
        self.confirmed = false;
        self.result = None;
        self.progress = (1, "Libération du clavier");
        self.restored = false;
        let (tx, updates) = mpsc::channel();
        let (failed, failures) = mpsc::channel();
        let (decision, response) = mpsc::channel();
        let provider = self.browser.provider();
        let worker = thread::spawn(move || {
            if !shared.lock().unwrap().firmware_supported {
                return Err("RGB Bridge indisponible ou trop ancien".into());
            }
            let dir = model.directory();
            let _lease = keyboards::acquire_firmware(model.usb()).map_err(|e| e.to_string())?;
            let target = match &request {
                Request::Backup => None,
                Request::Install(image) => {
                    images::store(&dir, &image.bytes)?;
                    Some(image)
                }
            };
            let start = Instant::now();
            loop {
                {
                    let state = shared.lock().unwrap();
                    if !state.bridge_online || state.suspended || !state.firmware_supported {
                        return Err("RGB Bridge indisponible ou trop ancien".into());
                    }
                    if state.firmware_released == Some(model.usb())
                        && (model.usb() != (0x258a, 0x0016) || state.x51_inputs == 0)
                    {
                        break;
                    }
                }
                if start.elapsed() > Duration::from_secs(9) {
                    return Err("Clavier encore utilisé par RGB Bridge".into());
                }
                thread::sleep(Duration::from_millis(100));
            }
            (provider.run)(
                model,
                &dir,
                target,
                &|n, msg| {
                    let _ = tx.send((n, msg));
                },
                &|reason| failed.send(reason).is_ok() && response.recv() == Ok(true),
            )
        });
        self.job = Some(Job {
            worker,
            updates,
            failures,
            decision,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn firmware_header_follows_selection_and_links_to_the_matching_tag() {
        let mut m = Manager::default();
        m.show();
        assert!(m.release_tag().is_none());
        let models = catalog::models();
        m.model = Some(&models[0]);
        assert_eq!(m.release_tag(), Some("2.1.0-lamparray-r4"));
        for width in [1100, 1920] {
            assert_eq!(
                m.github_link(width, width - 95, 96).as_deref(),
                Some("https://github.com/fensoft/sinowisp/releases/tag/2.1.0-lamparray-r4")
            );
            assert!(m.github_link(width, width - 95, 144).is_none());
            assert!(m.github_link(width, 300, 96).is_none());
        }
        m.review = Some(Request::Install(Image {
            bytes: vec![],
            name: catalog::R1,
            hash: models[0].release.unwrap().older[0].1.into(),
        }));
        assert_eq!(m.release_tag(), Some("2.1.0-lamparray-r1"));
        m.dismiss();
        m.model = models.iter().find(|m| m.id == "apayado-k61");
        assert_eq!(m.release_tag(), Some("2.1.0-lamparray-r4"));
        m.review = Some(Request::Install(Image {
            bytes: vec![],
            name: "OEM",
            hash: m.model.unwrap().oem.unwrap().into(),
        }));
        assert_eq!(m.release_tag(), Some("original"));
        m.dismiss();
        m.model = models.iter().find(|m| m.boot.is_none());
        assert!(m.release_tag().is_none());
        assert!(m.github_link(1100, 1005, 96).is_none());
    }

    #[test]
    fn x51_requires_two_explicit_actions_after_review() {
        let mut app = App::with_state(initial(Profile::default()));
        app.tab = 5;
        app.click(531, 33, false);
        assert!(app.firmware.open);
        app.click(517, 180, false);
        app.click(314, 236, false);
        assert!(matches!(app.firmware.review, Some(Request::Backup)));
        app.click(935, 530, false);
        assert!(!app.firmware.confirmed);
        assert!(!app.firmware.running());
        app.click(500, 449, false);
        assert!(app.firmware.confirmed);
        app.click(320, 530, false);
        assert!(!app.firmware.confirmed && app.firmware.review.is_none());
        assert!(!app.firmware.running());
    }
}

fn hit(x: i32, y: i32, l: i32, t: i32, w: i32) -> bool {
    (l..l + w).contains(&x) && (t..t + 36).contains(&y)
}

impl App {
    pub(super) fn firmware_click(&mut self, x: i32, y: i32) {
        let m = &mut self.firmware;
        if let Some(url) = m.github_link(self.layout.w, x, y) {
            crate::platform::open_url(&url);
            return;
        }
        if m.download.is_some() {
            return;
        }
        if let Some(job) = &m.job {
            if m.recovery.is_some() && (hit(x, y, 235, 485, 170) || hit(x, y, 685, 485, 355)) {
                m.restored = x >= 685;
                let _ = job.decision.send(m.restored);
                m.recovery = None;
            }
            return;
        }
        let (left, top, width) = if m.model.is_some() {
            (227, 83, 128)
        } else {
            (215, 82, 140)
        };
        if hit(x, y, left, top, width) {
            m.dismiss();
            return;
        }
        let Some(model) = m.model else {
            m.model = m.browser.click(x, y, self.layout.w);
            m.inventory();
            return;
        };
        if m.review.is_some() {
            if hit(x, y, 235, 437, 800) {
                m.confirmed = !m.confirmed;
            } else if hit(x, y, 235, 515, 170) {
                m.dismiss();
            } else if hit(x, y, 777, 515, 270) {
                m.begin(self.shared.clone());
            }
            return;
        }
        let dir = model.directory();
        if hit(x, y, 235, 385, 250) {
            if let Err(e) = fs::create_dir_all(&dir).and_then(|_| {
                #[cfg(windows)]
                let mut cmd = std::process::Command::new("explorer.exe");
                #[cfg(not(windows))]
                let mut cmd = std::process::Command::new("open");
                cmd.arg(&dir).spawn()
            }) {
                m.result = Some(Err(e.to_string()));
            }
            return;
        }
        let target = if hit(x, y, 235, 226, 250) {
            m.review = Some(Request::Backup);
            m.result = None;
            return;
        } else if hit(x, y, 505, 226, 250) && model.release.is_some() {
            if !m.smk {
                m.result = None;
                m.progress = Default::default();
                let provider = m.browser.provider();
                m.download = Some(thread::spawn(move || (provider.fetch)(model)));
                return;
            }
            model.release.map(|r| r.hash)
        } else if hit(x, y, 775, 226, 272) && m.stock {
            model.oem
        } else if hit(x, y, 505, 385, 250) && model.boot.is_some() {
            None
        } else {
            return;
        };
        let chosen = match target {
            Some(hash) => images::cached(model, &dir, hash)
                .ok_or_else(|| "Image absente ou altérée".to_string()),
            None => match crate::platform::choose_firmware() {
                Ok(Some(p)) => images::load(model, &p),
                Ok(None) => return,
                Err(e) => Err(e),
            },
        };
        m.result = None;
        m.progress = Default::default();
        match chosen {
            Ok(image) => m.review = Some(Request::Install(image)),
            Err(e) => m.result = Some(Err(e)),
        }
    }

    pub(super) fn draw_firmware(&self, c: &Canvas) {
        let m = &self.firmware;
        let w = self.layout.w - 240;
        let Some(model) = m.model else {
            m.browser.draw(c, self.layout.w);
            return;
        };
        let tag = m.release_tag().filter(|_| !m.running());
        c.rect(215, 72, w, 58, 15, PANEL);
        if !m.running() {
            c.button(
                227,
                83,
                128,
                if m.review.is_some() {
                    "Annuler"
                } else {
                    "‹  Modèles"
                },
                false,
            );
        }
        c.label(
            375,
            85,
            if tag.is_some() { w - 578 } else { w - 180 },
            19,
            WHITE,
            &model.name,
        );
        if let Some(tag) = tag {
            let left = self.layout.w - 416;
            c.rect(left - 17, 83, 1, 36, 0, 0x353d49);
            c.text(
                left,
                78,
                230,
                19,
                13,
                DIM,
                if matches!(m.review, Some(Request::Install(_))) {
                    "Version sélectionnée"
                } else {
                    "Version disponible"
                },
                false,
            );
            c.text(left, 96, 230, 25, 16, MINT, tag, false);
            c.button(self.layout.w - 164, 83, 124, "GitHub  ↗", false);
        }
        c.rect(215, 138, w, 155, 16, PANEL);
        c.label(
            235,
            152,
            w - 40,
            18,
            WHITE,
            &format!(
                "{}   ·   USB {}{}",
                m.browser.provider().name,
                model.usb_label(),
                if matches!(model.id, "zero-x51" | "apayado-k61") {
                    tr("   ·   Firmware expérimental")
                } else {
                    ""
                }
            ),
        );
        c.label(
            235,
            183,
            w - 40,
            14,
            DIM,
            &format!(
                "Application : {} KiB   ·   Bootloader : {} KiB   ·   {}",
                model.app() / 1024,
                model.spec.platform.bootloader_size / 1024,
                model.release.map_or_else(
                    || if model.oem.is_some() {
                        "OEM".into()
                    } else {
                        tr("Sauvegarde seule").into()
                    },
                    |r| format!(
                        "{} LED · {}",
                        r.leds,
                        if r.mono { tr("Monochrome") } else { "RGB" }
                    )
                )
            ),
        );
        if m.download.is_some() {
            c.label(
                235,
                232,
                w - 40,
                16,
                MINT,
                "Téléchargement et vérification de l’image Fensoft…",
            );
            return;
        }
        if m.running() {
            if let Some(reason) = &m.recovery {
                c.label(
                    235,
                    232,
                    w - 40,
                    16,
                    0xff9868,
                    "Échec d’écriture ou de vérification",
                );
                c.label(235, 319, w - 40, 15, WHITE, reason);
                c.label(
                    235,
                    370,
                    w - 40,
                    16,
                    WHITE,
                    "Ne débranche pas le clavier. La restauration réécrira la sauvegarde vérifiée.",
                );
                c.label(235,409,w-40,15,DIM,"Cette tentative utilise la même connexion USB. Arrêter peut laisser le clavier en mode ISP.");
                c.button(235, 485, 170, "Arrêter", false);
                c.button(685, 485, 355, "Restaurer la sauvegarde vérifiée", true);
                return;
            }
            let (n, label) = m.progress;
            c.label(235, 230, w - 150, 18, MINT, label);
            c.label(974, 230, 80, 17, WHITE, &format!("{n} %"));
            c.rect(235, 271, w - 40, 6, 3, BG);
            c.rect(235, 271, ((w - 40) * i32::from(n) / 100).max(5), 6, 3, MINT);
            c.label(
                235,
                327,
                w - 40,
                18,
                0xffbb78,
                "Ne débranche pas le clavier et ne ferme pas Studio.",
            );
            return;
        }
        if let Some(request) = &m.review {
            let writing = matches!(request, Request::Install(_));
            match request {
                Request::Install(image) => {
                    c.label(235, 218, w - 40, 17, MINT, image.name);
                    c.label(
                        235,
                        249,
                        w - 40,
                        14,
                        DIM,
                        &format!("SHA-256   {}", image.hash),
                    );
                }
                Request::Backup => c.label(
                    235,
                    231,
                    w - 40,
                    17,
                    MINT,
                    "Double lecture et sauvegarde locale",
                ),
            }
            c.rect(215, 310, w, 279, 16, PANEL);
            c.label(
                235,
                324,
                w - 40,
                16,
                0xffbb78,
                "Le clavier sera indisponible en mode ISP. Il faudra le rebrancher à la fin.",
            );
            c.label(235,359,w-40,15,WHITE,if writing{
                "Après sauvegarde, l’application sera remplacée. Une coupure peut bloquer le clavier."
            }else{"Sinowisp active la lecture via le bootloader, sans effacer l’application."});
            c.label(
                235,
                390,
                w - 40,
                15,
                DIM,
                "Débranche les autres claviers Sinowealth. Vérifie le modèle sur l’étiquette.",
            );
            c.button(
                235,
                437,
                800,
                &format!(
                    "{} : {}",
                    if m.confirmed {
                        tr("✓  Modèle confirmé")
                    } else {
                        tr("Je confirme le modèle et la disposition")
                    },
                    model.name
                ),
                m.confirmed,
            );
            c.button(235, 515, 170, "Annuler", false);
            if m.confirmed {
                c.button(
                    777,
                    515,
                    270,
                    if writing {
                        "Écrire le firmware"
                    } else {
                        "Démarrer la sauvegarde"
                    },
                    true,
                );
            }
            return;
        }
        c.button(235, 226, 250, "Sauvegarder le firmware", false);
        if model.release.is_some() {
            c.button(
                505,
                226,
                250,
                if m.smk {
                    "Installer LampArray"
                } else {
                    "Télécharger LampArray"
                },
                false,
            );
        }
        if model.oem.is_some() {
            if m.stock {
                c.button(775, 226, 272, "Restaurer le firmware OEM", false);
            } else {
                c.text(775, 226, 272, 36, 14, DIM, "Image OEM absente", true);
            }
        }
        c.rect(215, 309, w, 139, 16, PANEL);
        c.label(
            235,
            321,
            w - 40,
            17,
            WHITE,
            if model.boot.is_some() {
                "Images locales vérifiées"
            } else {
                "Sauvegarde seule"
            },
        );
        c.label(
            235,
            348,
            w - 40,
            14,
            DIM,
            if model.boot.is_some() {
                "Choisis une image .bin ou .hex de ce modèle. Les dumps complets sont refusés."
            } else {
                "Sinowisp connaît ce profil, mais Fensoft ne publie pas de firmware pour ce modèle."
            },
        );
        c.button(235, 385, 250, "Ouvrir les sauvegardes", false);
        if model.boot.is_some() {
            c.button(505, 385, 250, "Choisir un fichier…", false);
        }
        c.rect(215, 464, w, 147, 16, PANEL);
        match &m.result {
            None => {
                c.label(
                    235,
                    480,
                    w - 40,
                    17,
                    WHITE,
                    "Version installée non publiée par le clavier",
                );
                c.label(235,517,w-40,15,DIM,"La sauvegarde compare deux lectures avant de conserver une copie dans le dossier du modèle.");
                c.label(235,552,w-40,15,DIM,"Le modèle et la disposition doivent correspondre, même si les identifiants USB sont identiques.");
            }
            Some(result) => {
                match result {
                    Ok(name) => {
                        c.label(
                            235,
                            480,
                            w - 40,
                            17,
                            MINT,
                            if model.boot.is_none() {
                                "Sauvegarde vérifiée"
                            } else if m.restored {
                                "Sauvegarde restaurée"
                            } else {
                                "Firmware vérifié"
                            },
                        );
                        c.label(235, 517, w - 40, 16, WHITE, name);
                    }
                    Err(msg) => {
                        c.label(235, 480, w - 40, 17, 0xff9868, "Opération non terminée");
                        c.label(235, 517, w - 40, 15, WHITE, msg);
                    }
                }
                c.label(
                    235,
                    552,
                    w - 40,
                    15,
                    DIM,
                    if result.is_err() && m.progress.0 >= 45 {
                        "Écriture incomplète : une récupération matérielle peut être nécessaire."
                    } else {
                        "Si le clavier est en mode ISP, débranche puis rebranche son câble USB."
                    },
                );
            }
        }
    }
}
