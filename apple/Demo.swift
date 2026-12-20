// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
import SwiftUI
@_spi(Benchmark) import SMILe

final class Model: ObservableObject {
    let player: Player
    let bench = ProcessInfo.processInfo.environment["BENCH"]
    var samples: [UInt64] = []
    var intervals: [UInt64] = []
    var prior: UInt64?
    var documentTime: Int64 {
        if fixed >= 0 { return fixed }
        if bench == "cached" || bench == "rebuild" { return Int64(samples.count)*16 }
        return now
    }
    let cpu = clock()
    var probing = false
    let fixed: Int64
    let interactive: Bool
    let load: UInt64
    let origin = ProcessInfo.processInfo.systemUptime
    @Published var tick = 0
    var right = false
    var now: Int64 { Int64((ProcessInfo.processInfo.systemUptime - origin)*1000) }
    var task: Task<Void, Never>?
    init() {
        let args = ProcessInfo.processInfo.environment
        let name = args["ART"] ?? "gauge"
        interactive = ["gauge", "trail", "harbour"].contains(name)
        let url = Bundle.main.url(forResource: name, withExtension: "svg")!
        let data = try! Data(contentsOf: url)
        let start = DispatchTime.now().uptimeNanoseconds
        player = try! Player(data)
        load = DispatchTime.now().uptimeNanoseconds - start
        samples.reserveCapacity(180)
        intervals.reserveCapacity(179)
        player.rebuildPaths = bench == "rebuild"
        fixed = Int64(args["MS"] ?? "") ?? -1
        guard let file = Bundle.main.url(forResource: interactive ? "input" : name, withExtension: "txt") else { return }
        for line in try! String(contentsOf: file, encoding: .utf8).split(separator: "\n") {
            let a = line.split(separator: " ")
            let at = Int64(a[0])!
            if at > fixed { break }
            try! player.input(at, String(a[1]), Player.Property(rawValue: Int32(a[2])!)!, Float(a[3])!)
        }
    }
    func schedule(_ wake: Int64) {
        task?.cancel()
        guard wake != 0 else { return }
        if fixed >= 0 && (bench != "fixed" || samples.count >= 25) { return }
        let delay = wake < 0 ? 16 : max(1, wake-now)
        task = Task { @MainActor [weak self] in
            do { try await Task.sleep(nanoseconds: UInt64(delay)*1_000_000) } catch { return }
            self?.tick += 1
        }
    }
    func probe() {
        guard !probing && bench == "probe" else { return }
        probing = true
        for delay in [500,570,1500] {
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(delay)) { self.tap() }
        }
    }
    func measure(_ start: UInt64, _ wake: Int64) {
        guard let bench else { return }
        if bench == "fixed" {
            guard samples.count < 25 else { return }
            samples.append(DispatchTime.now().uptimeNanoseconds - start)
            if let prior { intervals.append(start - prior) }
            prior = start
            if samples.count == 25 {
                let result = ["load": [load], "draw": samples, "interval": intervals]
                let url = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
                try! JSONEncoder().encode(result).write(to: url.appendingPathComponent("metrics.json"), options: .atomic)
            }
        } else if bench == "probe" {
            print("ms=\(now) wake=\(wake)")
        } else if samples.count < 180 {
            samples.append(DispatchTime.now().uptimeNanoseconds - start)
            if let prior { intervals.append(start - prior) }
            prior = start
            if samples.count == 180 {
                intervals.sort()
                let used = (clock()-cpu)*1000/CLOCKS_PER_SEC
                var r = rusage()
                getrusage(RUSAGE_SELF, &r)
                samples.sort()
                print("\(bench) frames=180 elapsed_ms=\(now) cpu_ms=\(used) p95_ns=\(samples[170]) p99_ns=\(samples[178]) interval95_ns=\(intervals[170]) peak_bytes=\(r.ru_maxrss)")
            }
        }
        fflush(stdout)
    }
    func tap() {
        guard fixed < 0 && interactive else { return }
        let t = now
        if bench == "probe" { print("tap=\(t)") }
        right.toggle()
        try! player.input(t, "hand", .rotate, right ? 37 : -55)
        try! player.input(t, "ping", .begin)
        tick += 1
    }
}

@main struct Demo: App {
    @StateObject private var model = Model()
    @Environment(\.scenePhase) var phase
    var body: some Scene {
        WindowGroup {
            let _ = model.tick
            Canvas { c, size in
                let s = floor(min(size.width, size.height)*0.8)
                c.translateBy(x: (size.width-s)/2, y: (size.height-s)/2)
                c.clip(to: Path(CGRect(x: 0, y: 0, width: s, height: s)))
                let start = DispatchTime.now().uptimeNanoseconds
                let wake = try! model.player.draw(c, model.documentTime, CGSize(width: s, height: s))
                model.measure(start, wake)
                model.schedule(phase == .active && model.samples.count < 180 ? (model.bench == "fixed" ? -1 : wake) : 0)
            }.ignoresSafeArea().contentShape(Rectangle()).onTapGesture { model.tap() }
                .onAppear { model.probe() }
                .onChange(of: phase) { _, state in
                    model.schedule(0)
                    if state == .active { model.tick += 1 }
                }
        }
    }
}
