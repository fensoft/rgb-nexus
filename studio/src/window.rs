//! Use logical pixels so hit testing, font scaling and previews agree.
slint::slint! {
    import { LineEdit, ComboBox, Button, Slider, Palette } from "std-widgets.slint";

    export struct Node {
        x: int, y: int, w: int, h: int, radius: int, ink: color,
        crop-x: int, crop-y: int, crop-w: int, crop-h: int,
        label: string, size: int, center: bool, bitmap: image,
    }
    export struct ScenePart {
        items: [Node], cached: bool,
    }
    export struct FieldRow {
        x: int, y: int, w: int, label: string, value: string, secret: bool, options: [string], index: int,
    }

    component SceneElement inherits Rectangle {
        in property <Node> entry;
        in property <length> unit;
        in property <bool> cache-text;
        clip: root.entry.crop-w > 0;
        x: (root.entry.x + root.entry.crop-x) * root.unit;
        y: (root.entry.y + root.entry.crop-y) * root.unit;
        width: (root.entry.crop-w > 0 ? root.entry.crop-w : root.entry.w) * root.unit;
        height: (root.entry.crop-h > 0 ? root.entry.crop-h : root.entry.h) * root.unit;
        Rectangle {
            x: -root.entry.crop-x * root.unit; y: -root.entry.crop-y * root.unit;
            width: root.entry.w * root.unit; height: root.entry.h * root.unit;
            background: root.entry.size == 0 ? root.entry.ink : transparent;
            border-radius: root.entry.radius * root.unit / 2;
            if root.entry.size > 0: Text {
                cache-rendering-hint: root.cache-text;
                width: parent.width; height: parent.height;
                text: root.entry.label; color: root.entry.ink;
                font-size: root.entry.size * root.unit;
                font-weight: root.entry.center || root.entry.size >= 20 ? 600 : 400;
                horizontal-alignment: root.entry.center ? center : left;
                vertical-alignment: center;
                overflow: elide;
            }
            if root.entry.size < 0: Image {
                width: parent.width; height: parent.height; source: root.entry.bitmap;
                image-fit: fill;
            }
        }
    }

    export component Studio inherits Window {
        title: "RGB Nexus Studio";
        // Embedded SVG gives winit a stable image cache key for the title bar.
        out property <image> app-icon: @image-url("../assets/studio.svg");
        icon: root.app-icon;
        init => { Palette.color-scheme = ColorScheme.dark; }
        background: #101217;
        default-font-size: 15px;
        preferred-width: 1100px;
        preferred-height: 720px;
        min-width: 770px;
        min-height: 504px;
        in property <[Node]> scene;
        in property <[ScenePart]> scene-parts;
        in property <bool> split-scene;
        in property <bool> cache-text;
        in property <int> logical-w: 1100;
        in property <int> logical-h: 720;
        out property <int> client-w: round(self.width / 1px);
        out property <int> client-h: round(self.height / 1px);
        private property <float> zoom: min(self.width / 1px / logical-w, self.height / 1px / logical-h);
        private property <length> unit: zoom * 1px;
        callback pointer(int, int, int, bool);
        callback typed(string);
        callback wheel(int, int, float);
        callback shortcut(string, bool);
        in property <int> search-x;
        in property <int> search-y;
        in property <int> search-width;
        in property <bool> filters-open;
        in property <string> search-hint;
        in-out property <string> search-query;
        callback search-edited(string);
        function clear-search() {
            root.search-query = "";
            root.search-edited("");
        }
        forward-focus: keys;
        keys := FocusScope {
            key-pressed(event) => {
                if root.dialog != "" {
                    if event.text == Key.Escape { root.respond(false); return accept; }
                    return reject;
                }
                if root.filters-open {
                    root.typed(event.text);
                    return accept;
                }
                if root.search-width > 0 && (event.modifiers.control || event.modifiers.meta)
                    && (event.text == "f" || event.text == "F") {
                    search-input.focus();
                    search-input.select-all();
                    return accept;
                }
                if search-input.has-focus { return reject; }
                if event.text == Key.Escape && root.search-width > 0 && root.search-query != "" {
                    root.clear-search();
                    return accept;
                }
                if event.modifiers.control || event.modifiers.meta {
                    root.shortcut(event.text,event.modifiers.shift);
                } else {
                    root.typed(event.text);
                }
                return accept;
            }
            Rectangle {
                width: root.logical-w * root.unit;
                height: root.logical-h * root.unit;
                if !root.split-scene: Rectangle {
                    for item in root.scene: SceneElement {
                        entry: item; unit: root.unit; cache-text: root.cache-text;
                    }
                }
                if root.split-scene: Rectangle {
                    for part in root.scene-parts: Rectangle {
                        cache-rendering-hint: part.cached && root.cache-text;
                        for item in part.items: SceneElement {
                            entry: item; unit: root.unit;
                            cache-text: !part.cached && root.cache-text;
                        }
                    }
                }
                area := TouchArea {
                    changed has-hover => {
                        if !self.has-hover && !self.pressed {root.pointer(0,-1,-1,false);}
                    }
                    pointer-event(e) => {
                        if e.button == PointerEventButton.left && e.kind == PointerEventKind.down {
                            keys.focus();
                            root.pointer(1, floor(self.mouse-x / root.unit), floor(self.mouse-y / root.unit), e.modifiers.control || e.modifiers.meta);
                        } else if e.kind == PointerEventKind.down && (e.button == PointerEventButton.middle || e.button == PointerEventButton.right) {
                            keys.focus();
                            root.pointer(e.button == PointerEventButton.middle ? 3 : 4, floor(self.mouse-x / root.unit), floor(self.mouse-y / root.unit), false);
                        } else if e.kind == PointerEventKind.cancel || ((e.button == PointerEventButton.left || e.button == PointerEventButton.middle) && e.kind == PointerEventKind.up) {
                            root.pointer(2, 0, 0, false);
                        }
                    }
                    moved => { root.pointer(0, floor(self.mouse-x / root.unit), floor(self.mouse-y / root.unit), false); }
                    scroll-event(e) => { root.wheel(floor(self.mouse-x / root.unit),floor(self.mouse-y / root.unit), e.delta-y / 1px); return accept; }
                }
                Rectangle {
                    x: root.search-x * root.unit;
                    y: root.search-y * root.unit;
                    width: root.search-width * root.unit;
                    height: 36 * root.unit;
                    visible: root.search-width > 0 && root.dialog == "";
                    search-input := LineEdit {
                        enabled: root.search-width > 0 && root.dialog == "" && !root.filters-open;
                        x: 0px; y: 0px;
                        width: parent.width - (root.search-query == "" ? 0px : 36 * root.unit);
                        height: parent.height;
                        font-size: 15 * root.unit;
                        placeholder-text: root.search-hint;
                        text <=> root.search-query;
                        edited(value) => { root.search-edited(value); }
                        accepted(value) => { keys.focus(); }
                        key-pressed(event) => {
                            if event.text == Key.Escape {
                                root.clear-search();
                                keys.focus();
                                return accept;
                            }
                            if event.text == Key.PageDown || event.text == Key.PageUp {
                                root.typed(event.text);
                                return accept;
                            }
                            return reject;
                        }
                    }
                    if root.search-query != "": Button {
                        x: parent.width - 32 * root.unit;
                        y: 0px; width: 32 * root.unit; height: parent.height;
                        text: "×";
                        clicked => { root.clear-search(); search-input.focus(); }
                    }
                    if root.filters-open: TouchArea {
                        clicked => { root.typed(Key.Escape); }
                    }
                }
            }
        }
        in property <string> dialog;
        in property <string> message;
        in property <string> dismiss-label;
        in property <string> problem;
        in property <string> action;
        in property <[FieldRow]> fields;
        in property <[color]> preview;
        in property <bool> color-mode;
        in-out property <color> swatch;
        callback change(int, string);
        callback respond(bool);
        changed dialog => { if self.dialog == "" { keys.focus(); } }
        if root.dialog != "": Rectangle {
            background: #080b10cc;
            TouchArea { scroll-event(e) => { return accept; } }
            Rectangle {
                background: #191d24; border-radius: 14px;
                width: min(736px, root.width - 24px);
                height: min(root.height - 16px, root.fields.length > 1 ? 600px : root.color-mode ? 342px : 265px);
                Text { x: 24px; y: 17px; width: parent.width - 48px; height: 32px;
                    font-size: 21px; font-weight: 600; color: #f2f5fc; text: root.dialog; overflow: elide; }
                Text { x: 24px; y: 54px; width: parent.width - 48px; height: root.dismiss-label != "" ? 120px : 44px;
                    font-size: 14px; color: #b7c5d6; wrap: word-wrap; text: root.message; }
                if !root.color-mode && root.dismiss-label == "": Flickable {
                    x: 24px; y: 100px; width: parent.width - 48px; height: parent.height - 185px;
                    viewport-width: self.width;
                    viewport-height: max(self.height, root.preview.length > 0 ? 410px : 55px);
                    if root.preview.length > 0: Rectangle {
                        x: 0px; y: 0px; width: 680px; height: 408px;
                        for panel in [0,1]: Rectangle {
                            x: panel * 350px; width: 326px; height: parent.height;
                            border-radius: 12px; background: #141920;
                            Text { x: 12px; y: 6px; height: 22px; font-size: 16px; color: #5de6bd; text: panel == 0 ? "Light output" : "Mapping"; }
                        }
                        Text { x: 362px; y: 148px; color: #5de6bd; text: "Canvas region"; }
                        Text { x: 12px; y: 94px; color: #5de6bd; text: root.fields.length == 9 ? "Output preview" : "Device settings"; }
                        for pixel[n] in root.preview: Rectangle {
                            visible: n >= 96 || root.fields.length == 9;
                            x: n < 96 ? 19px + mod(n,16)*18px : 374px + mod(n - 96,20)*14px;
                            y: n < 96 ? 149px + floor(n/16)*20px : 316px + floor((n - 96)/20)*15px;
                            width: n < 96 ? 15px : 11px; height: n < 96 ? 17px : 12px;
                            background: pixel; border-radius: 2px;
                        }
                        if root.fields.length == 9: Text { x: 14px; y: 292px; color: #9ca8b8; font-size: 14px; text: "Sample colors · changes apply on save"; }
                    }
                    for field[i] in root.fields: Rectangle {
                        x: field.x*1px; y: field.y*1px;
                        width: field.w*1px; height: 56px;
                        Text { y: 0px; text: field.label; width: parent.width; height: 19px; color: #b7c5d6; font-size: 13px; overflow: elide; }
                        if field.options.length == 0: LineEdit {
                            y: 20px; width: parent.width; height: 32px;
                            text: field.value; input-type: field.secret ? password : text;
                            edited => { root.change(i, self.text); }
                            accepted => { if root.fields.length == 1 { root.respond(true); } }
                        }
                        if field.options.length > 0: ComboBox {
                            y: 20px; width: parent.width; height: 32px;
                            model: field.options; current-index: field.index;
                            selected(value) => { root.change(i, value); }
                        }
                    }
                }
                if root.color-mode: Rectangle {
                    x: 24px; y: 100px; width: parent.width - 48px; height: 145px;
                    Rectangle { x: 0px; y: 5px; width: 110px; height: 110px; border-radius: 10px; background: root.swatch; }
                    for channel[i] in ["R", "G", "B"]: Rectangle {
                        x: 130px; y: i * 40px; width: parent.width - 130px; height: 36px;
                        Text { x: 0px; text: channel; width: 24px; color: #f2f5fc; vertical-alignment: center; }
                        track := Slider {
                            x: 30px; width: parent.width - 82px; maximum: 255;
                            value: i == 0 ? root.swatch.red : i == 1 ? root.swatch.green : root.swatch.blue;
                            changed(v) => { root.swatch = rgb(i == 0 ? v : root.swatch.red, i == 1 ? v : root.swatch.green, i == 2 ? v : root.swatch.blue); }
                        }
                        Text { x: parent.width - 45px; width: 45px; text: round(track.value); color: #5de6bd; vertical-alignment: center; }
                    }
                }
                Text { x: 24px; y: parent.height - 90px; width: parent.width - 48px; height: 32px;
                    color: #ff9868; text: root.problem; font-size: 14px; wrap: word-wrap; }
                Button { x: parent.width - 284px; y: parent.height - 50px; height: 34px; width: 120px;
                    text: root.dismiss-label != "" ? root.dismiss-label : root.action == "" ? "Close" : "Cancel"; clicked => { root.respond(false); } }
                if root.action != "": Button { x: parent.width - 150px; y: parent.height - 50px; height: 34px; width: 126px;
                    text: root.action; primary: true; clicked => { root.respond(true); } }
            }
        }
    }
}
