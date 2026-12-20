// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
import SwiftUI
import SMILe

@main struct Demo: App {
    var body: some Scene {
        WindowGroup {
            Canvas { context, size in
                let svg = """
                <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
                  <circle id="light" cx="50" cy="50" r="12" fill="#ffac24">
                    <animate id="go" attributeName="r" begin="indefinite" dur="100ms" values="12;32"/>
                  </circle>
                </svg>
                """
                let player = try! Player(Data(svg.utf8))
                func draw(_ time: Int64, _ expected: Int64) {
                    let wake = try! player.draw(context, time, size)
                    precondition(wake == expected)
                }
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
                print("SMILe consumer passed")
                fflush(stdout)
            }
        }
    }
}
