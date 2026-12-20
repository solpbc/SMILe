// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
import SMILe
import SwiftUI

@main struct Demo: App {
  var body: some Scene {
    WindowGroup {
      Canvas { context, size in
        let svg = """
          <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
            <circle id="light" cx="50" cy="50" r="12" fill="#ffac24">
              <animate id="go" attributeName="r" begin="indefinite" dur="100ms" values="12;32"/>
            </circle><text id="note" y="14">start</text>
          </svg>
          """
        let player = try! Player(Data(svg.utf8))
        func draw(_ time: Int64, _ expected: Int64) {
          let wake = try! player.draw(context, time, size)
          precondition(wake == expected)
        }
        try! player.setText("note", "夜 & day")
        precondition((try? player.setText("note", "x\ny")) == nil)
        try! player.input(0, "go", .begin)
        do {
          try player.input(0, "bad\0id", .begin)
          fatalError("Expected invalid id")
        } catch {}
        draw(0, 0)
        try! player.input(0, "go", .begin)
        try! player.input(20, "light", .fill, 0x22ee88)
        try! player.input(35, "go", .begin)
        draw(110, -1)
        draw(135, 0)
        player.reset()
        draw(0, 0)
        let mixed = Data("""
          <svg xmlns="http://www.w3.org/2000/svg" width="100" height="100">
            <title>Δ</title><desc>Signal</desc><unknown/>
            <circle cx="50" cy="50" r="20" fill="currentColor"/>
          </svg>
          """.utf8)
        precondition((try? Player(mixed)) == nil)
        for rgb: UInt32 in [0xef3070, 0x11bb55] {
          let imported = try! Player(mixed, mode: .loose, color: rgb)
          precondition(imported.title == "Δ" && imported.description == "Signal")
          precondition(imported.warnings.contains("unknown"))
          var tile = context
          tile.translateBy(x: size.width * (rgb == 0xef3070 ? -0.25 : 0.25), y: 0)
          let _ = try! imported.draw(tile, 0, size)
        }
        let path = Data("""
          <svg xmlns="http://www.w3.org/2000/svg" width="100" height="100">
            <path fill="#31aafa" d="M30 10H44V28H30Z">
              <animate attributeName="d" to="M56 10H70V28H56Z" dur="1s" fill="freeze"/>
            </path>
          </svg>
          """.utf8)
        let p = try! Player(path)
        let q = try! Player(path)
        var scratch = context
        scratch.clip(to: Path())
        _ = try! p.draw(scratch, 5000, size)
        precondition((try? p.draw(scratch, 0, size)) == nil)
        p.reset()
        _ = try! p.draw(context, 0, size)
        _ = try! q.draw(context, 5000, size)
        let label = try! Player(Data("""
          <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
            <text id="n" x="50" y="82" text-anchor="middle" font-size="10" fill="#fc47d1">word</text>
          </svg>
          """.utf8))
        for step in 0...2 {
          if step == 1 { try! label.setText("n", "") }
          if step == 2 { label.reset() }
          var slice = context
          slice.translateBy(x: CGFloat(step - 1) * size.width / 4, y: 0)
          _ = try! label.draw(slice, 0, size)
        }
        let available = CGSize(width: 220, height: 260)
        let margin: CGFloat = max(14, 32)
        let side = Player.squareSide(available, inset: margin, round: true)
        precondition(side * sqrt(2) <= 220 - 2 * margin)
        precondition((side + 1) * sqrt(2) > 220 - 2 * margin)
        precondition(Player.squareSide(available, round: false) == 220)
        print("SMILe consumer passed")
        fflush(stdout)
      }
    }
  }
}
