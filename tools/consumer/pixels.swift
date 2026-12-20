// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
import Foundation
import ImageIO
import CoreGraphics

let source = CGImageSourceCreateWithURL(URL(fileURLWithPath: "smoke.png") as CFURL, nil)!
let image = CGImageSourceCreateImageAtIndex(source, 0, nil)!
let w = image.width
let h = image.height
let context = CGContext(
  data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
  space: CGColorSpace(name: CGColorSpace.sRGB)!,
  bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
context.draw(image, in: CGRect(x: 0, y: 0, width: w, height: h))
let pixels = context.data!.assumingMemoryBound(to: UInt8.self)
for (x, rgb) in [(0.25, 0xef3070), (0.75, 0x11bb55), (0.37, 0x31aafa), (0.63, 0x31aafa)] {
  let column = Int(x * Double(w))
  let count = (0..<h).filter { y in
    let offset = (y * w + column) * 4
    return (0..<3).allSatisfy { i in
      abs(Int(pixels[offset + i]) - ((rgb >> ((2 - i) * 8)) & 255)) < 8
    }
  }.count
  precondition(count > 10, "Missing color at \(column)")
}

for step in 0...2 {
  let centre = w * (step + 1) / 4
  var ink = 0
  for x in (centre - w/9)..<(centre + w/9) {
    for y in 0..<h {
      let p = pixels.advanced(by: (y * w + x) * 4)
      if p[0] > 220 && p[1] < 100 && p[2] > 180 { ink += 1 }
    }
  }
  precondition(step == 1 ? ink == 0 : ink > 15, "Wrong label at step \(step)")
}
