import AppKit

struct Catalogue: Decodable { let effects: [String]; let families: [[String]] }
struct Status: Decodable { let detected:[String]; let outputs: [String:Int]; let notes: [String:String]; let errors: [String:String]; let frames: UInt64 }
func info<T: Decodable>(_ list: Bool) -> T {
    let p = hub_info(list)!
    defer { hub_free(p) }
    return try! JSONDecoder().decode(T.self, from: Data(String(cString:p).utf8))
}

final class Preview: NSView {
    var pixels = [UInt8](repeating: 0, count: 396)
    override func draw(_ dirty: NSRect) {
        NSColor(calibratedWhite: 0.06, alpha: 1).setFill()
        NSBezierPath(roundedRect: bounds, xRadius: 14, yRadius: 14).fill()
        let step = min((bounds.width-20)/22, (bounds.height-20)/6)
        for i in 0..<132 {
            let j = i*3
            if pixels[j] | pixels[j+1] | pixels[j+2] == 0 { continue }
            NSColor(srgbRed: CGFloat(pixels[j])/255, green: CGFloat(pixels[j+1])/255,
                    blue: CGFloat(pixels[j+2])/255, alpha: 1).setFill()
            let r = NSRect(x: bounds.midX + CGFloat(i%22-11)*step,
                           y: bounds.midY + CGFloat(2-i/22)*step, width: step-3, height: step-3)
            NSBezierPath(roundedRect:r, xRadius:4, yRadius:4).fill()
        }
    }
}

final class Hub: NSObject, NSApplicationDelegate {
    let catalog: Catalogue = info(true)
    let prefs = UserDefaults.standard
    let preview = Preview()
    let picker = NSPopUpButton()
    let brightness = NSSlider(value:1, minValue:0, maxValue:1, target:nil, action:nil)
    let speed = NSSlider(value:1, minValue:0.1, maxValue:4, target:nil, action:nil)
    let status = NSTextField(labelWithString:"Searching for outputs…")
    var disabled = Set<Int>()
    var switches = [NSButton]()
    var outputRows = [NSStackView]()
    var selectedGroup = 0
    var showAll = false
    var clock: Float = 0
    var tick = 0
    var window: NSWindow!
    var asleep = false

    @objc func aboutHub(_ sender: Any) {
        let dialog = NSAlert()
        dialog.messageText = "About RGB Nexus"
        let version = Bundle.main.object(forInfoDictionaryKey:"CFBundleShortVersionString") as? String ?? ""
        dialog.informativeText = "Version " + version + "  /  Created by Fensoft"
        if let url = Bundle.main.url(forResource:"fensoft",withExtension:"png"), let icon = NSImage(contentsOf:url) { dialog.icon = icon }
        dialog.addButton(withTitle:"Close")
        dialog.addButton(withTitle:"github.com/fensoft")
        if dialog.runModal() == .alertSecondButtonReturn { NSWorkspace.shared.open(URL(string:"https://github.com/fensoft")!) }
    }
    private struct Backup: Codable {
        let format: String
        let version: Int
        let effect: String
        let brightness: Float
        let speed: Float
        let outputs: [String:Bool]
    }
    @objc func exportSettings(_ sender: Any) {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = "RGB Nexus settings.json"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        var outputs = [String:Bool]()
        for (i,f) in catalog.families.enumerated() { outputs[f[0]] = !disabled.contains(i) }
        let backup = Backup(format:"rgb-hub/macos",version:1,effect:catalog.effects[picker.indexOfSelectedItem],
            brightness:brightness.floatValue,speed:speed.floatValue,outputs:outputs)
        do {
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.prettyPrinted,.sortedKeys]
            try encoder.encode(backup).write(to:url,options:.atomic)
        } catch { NSAlert(error:error).runModal() }
    }
    @objc func importSettings(_ sender: Any) {
        let panel = NSOpenPanel()
        panel.allowsMultipleSelection = false
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do {
            let data = try Data(contentsOf:url,options:.mappedIfSafe)
            guard data.count <= 8388608 else { throw CocoaError(.fileReadTooLarge) }
            let b = try JSONDecoder().decode(Backup.self,from:data)
            guard b.format == "rgb-hub/macos", b.version == 1, (0...1).contains(b.brightness),
                (0.1...4).contains(b.speed), let index = catalog.effects.firstIndex(of:b.effect)
                else { throw CocoaError(.fileReadCorruptFile) }
            let alert = NSAlert()
            alert.messageText = "Replace current RGB Nexus settings?"
            alert.informativeText = "Device connection details will stay unchanged."
            alert.addButton(withTitle:"Cancel")
            alert.addButton(withTitle:"Import")
            guard alert.runModal() == .alertSecondButtonReturn else { return }
            picker.selectItem(at:index)
            brightness.floatValue = b.brightness
            speed.floatValue = b.speed
            for (i,f) in catalog.families.enumerated() {
                let enabled = b.outputs[f[0]] ?? true
                prefs.set(enabled,forKey:"output."+f[0])
                if enabled { disabled.remove(i) } else { disabled.insert(i) }
                switches[i].title = enabled ? "Disable" : "Enable"
                hub_enable(UInt32(i), enabled)
            }
            changed(picker)
            filterOutputs()
        } catch { NSAlert(error:error).runModal() }
    }
    func applicationDidFinishLaunching(_ note: Notification) {
        let bar = NSMenu()
        let item = NSMenuItem()
        bar.addItem(item)
        let menu = NSMenu()
        item.submenu = menu
        menu.addItem(withTitle:"About RGB Nexus",action:#selector(aboutHub(_:)),keyEquivalent:"").target = self
        menu.addItem(.separator())
        menu.addItem(withTitle:"Import Settings...",action:#selector(importSettings(_:)),keyEquivalent:"").target = self
        menu.addItem(withTitle:"Export Settings...",action:#selector(exportSettings(_:)),keyEquivalent:"").target = self
        menu.addItem(.separator())
        menu.addItem(withTitle:"Hide RGB Nexus",action:#selector(NSApplication.hide(_:)),keyEquivalent:"h")
        menu.addItem(withTitle:"Quit RGB Nexus",action:#selector(NSApplication.terminate(_:)),keyEquivalent:"q")
        NSApp.mainMenu = bar
        window = NSWindow(contentRect:NSRect(x:0,y:0,width:780,height:628),
                          styleMask:[.titled,.closable,.miniaturizable,.resizable],backing:.buffered,defer:false)
        window.title = "RGB Nexus"
        window.contentMinSize = window.contentLayoutRect.size
        window.isReleasedWhenClosed = false
        let stack = NSStackView()
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 14
        let root = window.contentView!
        root.addSubview(stack)
        stack.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([stack.leadingAnchor.constraint(equalTo:root.leadingAnchor,constant:24),
          stack.trailingAnchor.constraint(equalTo:root.trailingAnchor,constant:-24),
          stack.topAnchor.constraint(equalTo:root.topAnchor,constant:20)])
        func title(_ text:String) {
            let label = NSTextField(labelWithString:text)
            label.font = .systemFont(ofSize:21,weight:.semibold)
            stack.addArrangedSubview(label)
        }
        title("Lighting")
        stack.addArrangedSubview(preview)
        preview.widthAnchor.constraint(equalTo:stack.widthAnchor).isActive = true
        preview.heightAnchor.constraint(equalTo:root.heightAnchor, multiplier:0.35).isActive = true
        picker.addItems(withTitles:catalog.effects.map { $0.replacingOccurrences(of:"_",with:" ").capitalized })
        picker.selectItem(at:catalog.effects.firstIndex(of:prefs.string(forKey:"effect") ?? "") ?? 0)
        prefs.register(defaults:["brightness":1.0,"speed":1.0,"output.lamp":true])
        brightness.floatValue = prefs.float(forKey:"brightness")
        speed.floatValue = prefs.float(forKey:"speed")
        for control in [picker as NSControl,brightness,speed] {
            control.target = self
            control.action = #selector(changed(_:))
        }
        let row = NSStackView(views:[picker,NSTextField(labelWithString:"Brightness"),brightness,
                                    NSTextField(labelWithString:"Speed"),speed])
        row.spacing = 12
        stack.addArrangedSubview(row)
        row.widthAnchor.constraint(equalTo:stack.widthAnchor).isActive = true
        let groups = NSSegmentedControl(labels:["Keyboards","Accessories","LAN / Serial"],trackingMode:.selectOne,target:self,action:#selector(groupChanged(_:)))
        groups.selectedSegment = 0
        let reveal = NSButton(title:"Show all",target:self,action:#selector(toggleAll(_:)))
        stack.addArrangedSubview(NSStackView(views:[groups,reveal]))
        let columns = NSStackView()
        columns.distribution = .fillEqually
        columns.alignment = .top
        stack.addArrangedSubview(columns)
        columns.widthAnchor.constraint(equalTo:stack.widthAnchor).isActive = true
        for _ in 0..<3 {
            let col = NSStackView()
            col.orientation = .vertical
            col.alignment = .leading
            columns.addArrangedSubview(col)
        }
        for (i,f) in catalog.families.enumerated() {
            let b = NSButton(title:"Disable",target:self,action:#selector(changed(_:)))
            b.tag = i
            b.toolTip = f[2]
            let enabled = ((prefs.object(forKey:"output."+f[0]) as? Bool) ?? true)
            b.title = enabled ? "Disable" : "Enable"
            if !enabled { disabled.insert(i) }
            hub_enable(UInt32(i),enabled)
            switches.append(b)
            let gear = NSButton(title:"⚙",target:self,action:#selector(configure(_:)))
            gear.tag = i
            gear.toolTip = f[1] + " settings"
            let output = NSStackView(views:[NSTextField(labelWithString:f[1]),gear,b])
            outputRows.append(output)
            output.isHidden = true
            b.isEnabled = i >= 27
            (columns.arrangedSubviews[i%3] as! NSStackView).addArrangedSubview(output)
        }
        stack.addArrangedSubview(status)
        status.lineBreakMode = .byTruncatingTail
        status.widthAnchor.constraint(equalTo:stack.widthAnchor).isActive = true
        window.center()
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps:true)
        let nc = NSWorkspace.shared.notificationCenter
        nc.addObserver(self,selector:#selector(sleepChanged(_:)),name:NSWorkspace.willSleepNotification,object:nil)
        nc.addObserver(self,selector:#selector(sleepChanged(_:)),name:NSWorkspace.didWakeNotification,object:nil)
        hub_start()
        let timer = Timer(timeInterval:1.0/30,target:self,selector:#selector(frame(_:)),userInfo:nil,repeats:true)
        RunLoop.main.add(timer,forMode:.common)
    }
    @objc func groupChanged(_ sender:NSSegmentedControl) {
        selectedGroup = sender.selectedSegment
        filterOutputs()
    }
    @objc func toggleAll(_ sender:NSButton) {
        showAll.toggle()
        sender.title = showAll ? "Active only" : "Show all"
        filterOutputs()
    }
    func filterOutputs() {
        for (i,b) in outputRows.enumerated() {
            let group = i < 13 ? 0 : (i < 27 ? 1 : 2)
            b.isHidden = group != selectedGroup || (!showAll && (!switches[i].isEnabled || disabled.contains(i)))
        }
    }
    @objc func configure(_ sender:NSButton) {
        struct Field: Decodable { let key, label, value:String; let choices:[String] }
        struct Response: Decodable { let fields:[Field]?; let error:String? }
        let family = catalog.families[sender.tag]
        func request(_ input:String?) -> Response {
            let p = hub_settings(family[0],input)!
            defer { hub_free(p) }
            return try! JSONDecoder().decode(Response.self,from:Data(String(cString:p).utf8))
        }
        let result = request(nil)
        let alert = NSAlert()
        alert.messageText = family[1]
        guard let fields = result.fields else {
            alert.informativeText = result.error ?? "Cannot open settings"
            alert.runModal()
            return
        }
        alert.addButton(withTitle:"Save")
        alert.addButton(withTitle:"Cancel")
        alert.informativeText = family[2]
        let view = NSView(frame:NSRect(x:0,y:0,width:530,height:423))
        for (n,title) in ["Light output","Mapping"].enumerated() {
            let box = NSBox(frame:NSRect(x:CGFloat(n*270),y:0,width:260,height:420))
            box.title = title
            box.titleFont = .boldSystemFont(ofSize:14)
            view.addSubview(box)
        }
        let extra = fields.count - 9
        var controls = [NSControl]()
        for (i,f) in fields.enumerated() {
            let mapping = i >= extra + 2
            let row = mapping ? i-extra-2 : (i < extra ? i+2 : i-extra)
            let x = CGFloat(mapping ? 284 : 14)
            let y = CGFloat(343-row*55)
            let label = NSTextField(labelWithString:f.label)
            label.textColor = .secondaryLabelColor
            label.font = .systemFont(ofSize:12,weight:.medium)
            label.frame = NSRect(x:x,y:y+29,width:232,height:19)
            view.addSubview(label)
            let control:NSControl
            if f.choices.isEmpty {
                let text:NSTextField = (f.key == "token" || f.key == "password") ? NSSecureTextField() : NSTextField()
                text.stringValue = f.value
                control = text
            } else {
                let popup = NSPopUpButton()
                popup.addItems(withTitles:f.choices.map { $0 == "true" ? "On" : ($0 == "false" ? "Off" : $0.capitalized) })
                popup.selectItem(at:f.choices.firstIndex(of:f.value) ?? 0)
                control = popup
            }
            control.frame = NSRect(x:x,y:y+3,width:232,height:26)
            view.addSubview(control)
            controls.append(control)
        }
        alert.accessoryView = view
        while alert.runModal() == .alertFirstButtonReturn {
            let values = controls.enumerated().map { i,c in
                if let popup = c as? NSPopUpButton { return fields[i].choices[popup.indexOfSelectedItem] }
                return c.stringValue
            }
            let input = String(decoding:try! JSONEncoder().encode(values),as:UTF8.self)
            guard let error = request(input).error else { break }
            alert.informativeText = error
        }
    }
    @objc func sleepChanged(_ n:Notification) {
        asleep = n.name == NSWorkspace.willSleepNotification
        hub_suspend(asleep)
    }
    @objc func changed(_ sender:NSControl) {
        if sender === picker { clock = 0 }
        if let b = sender as? NSButton, sender !== picker {
            let enabled = disabled.remove(b.tag) != nil
            if !enabled { disabled.insert(b.tag) }
            b.title = enabled ? "Disable" : "Enable"
            prefs.set(enabled,forKey:"output."+catalog.families[b.tag][0])
            hub_enable(UInt32(b.tag),enabled)
            filterOutputs()
        }
        prefs.set(catalog.effects[picker.indexOfSelectedItem],forKey:"effect")
        prefs.set(speed.floatValue,forKey:"speed")
        prefs.set(brightness.floatValue,forKey:"brightness")
    }
    @objc func frame(_ timer:Timer) {
        guard !asleep else { return }
        clock += speed.floatValue/30
        hub_render(UInt32(picker.indexOfSelectedItem),clock,brightness.floatValue,&preview.pixels)
        preview.needsDisplay = true
        tick += 1
        if tick % 30 != 0 { return }
        let s:Status = info(false)
        for (i,b) in switches.enumerated() {
            let f = catalog.families[i]
            b.isEnabled = i >= 27 || s.detected.contains(f[0])
            let reason = s.errors[f[0]]
            let note = s.notes[f[0]]
            let failure = f[0] == "adalight" ? "Port error" : (i >= 27 ? "Net error" : "Error")
            let detail = reason != nil ? failure : (note.map { $0 == "Ready" ? $0 : "Setup" } ?? (s.outputs[f[0]].map { i >= 27 ? "TX" : "\($0) connected" } ?? ""))
            let label = outputRows[i].arrangedSubviews[0] as? NSTextField
            label?.stringValue = f[1] + (disabled.contains(i) || detail.isEmpty ? "" : " · " + detail)
            label?.toolTip = reason ?? note ?? f[2]
            b.toolTip = label?.toolTip
        }
        filterOutputs()
        let count = s.outputs.values.reduce(0,+)
        status.stringValue = s.errors.first.map { "\($0.key): \($0.value)" } ??
            (count == 0 ? "No active output · check USB and Input Monitoring permissions." :
             "\(count) outputs active  ·  \(s.frames) frames sent")
    }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender:NSApplication) -> Bool { true }
    func applicationWillTerminate(_ note:Notification) {
        hub_idle()
        Thread.sleep(forTimeInterval:0.08)
    }
}

if CommandLine.arguments.contains("--self-test") {
    let c:Catalogue = info(true)
    precondition(c.effects.count >= 50 && c.families.count == 38)
    var pixels = [UInt8](repeating:0,count:396)
    hub_render(0,0,1,&pixels)
    precondition(pixels.contains { $0 > 0 })
    hub_idle()
    exit(0)
}
let app = NSApplication.shared
let delegate = Hub()
app.delegate = delegate
app.setActivationPolicy(.regular)
app.run()