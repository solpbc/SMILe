// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
import SmileCore
import SwiftUI

public final class Player {
  public enum Property: Int32 {
    case begin, rotate, fillOpacity, strokeOpacity, scale, translateX, translateY, opacity, fill,
      stroke, x, y, radius, width, height, strokeWidth, end
  }
  public struct Failure: Error { public let reason: String }
  private let handle: OpaquePointer
  @_spi(Benchmark) public var rebuildPaths = false
  private let labels: [Text?]
  private let layers: [Image?]
  private let paths: [Path?]

  public enum LoadMode { case strict, loose }
  public let title: String
  public let description: String
  public let warnings: String

  public static func squareSide(_ size: CGSize, inset: CGFloat = 0, round: Bool) -> CGFloat {
    let side = max(0, min(size.width, size.height) - 2 * max(0, inset))
    return floor(round ? side / sqrt(2) : side)
  }
  public init(_ data: Data, mode: LoadMode = .strict, color: UInt32 = 0) throws {
    guard data.count <= 65536,
      let h = data.withUnsafeBytes({
        smile_open_with($0.bindMemory(to: UInt8.self).baseAddress, UInt32(data.count),
          mode == .strict ? 0 : 1, color)
      })
    else { throw Failure(reason: "Expected up to 65536 bytes") }
    let message = String(cString: smile_error(h))
    if !message.isEmpty {
      smile_close(h)
      throw Failure(reason: message)
    }
    func field(_ key: UInt32) -> String {
      var size: UInt32 = 0
      guard let p = smile_info(h, key, &size) else { return "" }
      return String(decoding: UnsafeBufferPointer(start: p, count: Int(size)), as: UTF8.self)
    }
    title = field(0)
    description = field(1)
    warnings = field(2)
    handle = h
    var count: UInt32 = 0
    let rows = smile_span(h, -1, &count)!
    labels = (0..<Int(count) / 24).map { index -> Text? in
      var size: UInt32 = 0
      guard let data = smile_text(h, UInt32(index), &size) else { return nil }
      let row = rows.advanced(by: index * 24)
      let label = String(
        decoding: UnsafeBufferPointer(start: data, count: Int(size)), as: UTF8.self)
      let design: Font.Design = [.serif, .default, .monospaced][Int(row[16])]
      let font = Font.system(
        size: CGFloat(row[9]), weight: row[17] == 1 ? .bold : .regular, design: design)
      return Text(verbatim: label).font(row[18] == 1 ? font.italic() : font)
    }
    layers = (0..<Int(count) / 24).map { index -> Image? in
      var size: UInt32 = 0
      guard let p = smile_pixels(h, UInt32(index), &size) else { return nil }
      let w = Int(rows[index * 24 + 16])
      let hgt = Int(rows[index * 24 + 17])
      let provider = CGDataProvider(data: Data(bytes: p, count: Int(size)) as CFData)!
      let cg = CGImage(
        width: w, height: hgt, bitsPerComponent: 8, bitsPerPixel: 32,
        bytesPerRow: w * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!,
        bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
        provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)!
      return Image(decorative: cg, scale: 1)
    }
    paths = (0..<Int(count) / 24).map { Self.path(h, $0) }
  }
  private static func path(_ h: OpaquePointer, _ index: Int) -> Path? {
    var n: UInt32 = 0
    let raw = smile_span(h, Int32(index), &n)!
    if n == 0 { return nil }
    var path = Path()
    var i = 0
    func point() -> CGPoint {
      defer { i += 2 }
      return CGPoint(x: CGFloat(raw[i]), y: CGFloat(raw[i + 1]))
    }
    while i < Int(n) {
      let op = raw[i]
      i += 1
      switch op {
      case 0: path.move(to: point())
      case 1: path.addLine(to: point())
      case 2:
        let a = point()
        let b = point()
        path.addCurve(to: point(), control1: a, control2: b)
      case 3:
        let a = point()
        path.addQuadCurve(to: point(), control: a)
      case 4: path.closeSubpath()
      default: preconditionFailure("Unknown path command")
      }
    }
    return path
  }
  deinit { smile_close(handle) }
  public func reset() { smile_reset(handle) }
  public func input(_ ms: Int64, _ id: String, _ kind: Property, _ value: Float = 0) throws {
    let status =
      id.utf8.contains(0)
      ? smile_queue(handle, ms, nil, kind.rawValue, value)
      : smile_queue(handle, ms, id, kind.rawValue, value)
    guard status == 0 else {
      throw Failure(reason: String(cString: smile_error(handle)))
    }
  }
  public func draw(_ context: GraphicsContext, _ ms: Int64, _ size: CGSize) throws -> Int64 {
    let wake = smile_draw(handle, ms, Float(size.width), Float(size.height))
    if wake < -1 { throw Failure(reason: String(cString: smile_error(handle))) }
    var n: UInt32 = 0
    let rows = smile_span(handle, -1, &n)!
    func render(_ context: GraphicsContext, _ range: Range<Int>) {
      var next = range.lowerBound
      while next < range.upperBound {
        let index = next
        next += 1
        let row = rows.advanced(by: index * 24)
        func f(_ i: Int) -> CGFloat { CGFloat(row[i]) }
        if row[6] == 7 || row[6] == 8 || row[6] == 9 {
          let end = Int(row[23])
          let circle = row[6] == 8
          let r = f(9)
          if r > 0 && (circle || f(10) > 0) {
            let cut = circle
              ? Path(ellipseIn: CGRect(x: f(7)-r, y: f(8)-r, width: 2*r, height: 2*r))
              : Path(CGRect(x: f(7), y: f(8), width: r, height: f(10)))
            var group = context
            group.clip(to: cut.applying(
              CGAffineTransform(a: f(0), b: f(1), c: f(2), d: f(3), tx: f(4), ty: f(5))))
            if row[6] == 9 {
              group.drawLayer { child in render(child, next..<end) }
            } else {
              render(group, next..<end)
            }
          }
          next = end
          continue
        }
        if row[6] == 0 || row[6] == 10 {
          var group = context
          if row[9] > 0 {
            let box = CGRect(x: 0, y: 0, width: f(9), height: f(10))
            group.clip(
              to: Path(box).applying(
                CGAffineTransform(a: f(0), b: f(1), c: f(2), d: f(3), tx: f(4), ty: f(5))))
          }
          let end = Int(row[23])
          if row[6] == 10 { group.blendMode = .destinationOut }
          if row[7] < 1 || row[6] == 10 {
            group.opacity = Double(row[7])
            group.drawLayer { child in render(child, next..<end) }
          } else {
            render(group, next..<end)
          }
          next = end
          continue
        }
        var c = context
        c.concatenate(CGAffineTransform(a: f(0), b: f(1), c: f(2), d: f(3), tx: f(4), ty: f(5)))
        let x = f(7)
        let y = f(8)
        let r = f(9)
        let b = row[6] == 1 ? r : f(10)
        if let label = labels[index] {
          if row[11] >= 0 {
            var run = c.resolve(label)
            run.shading = ink(11)
            let box = CGSize(width: 65536, height: 1024)
            let dx = run.measure(in: box).width * b / 2
            c.draw(
              run, at: CGPoint(x: x - dx, y: y - run.firstBaseline(in: box)), anchor: .topLeading)
          }
          continue
        }
        if let image = layers[index] {
          c.draw(image, in: CGRect(x: x, y: y, width: r, height: b))
          continue
        }
        let path: Path
        if let cached = ((rebuildPaths || row[23] == 1) && row[6] == 2 ? Self.path(handle, index) : paths[index]) {
          path = cached
        } else if r == 0 || b == 0 {
          continue
        } else if row[6] == 4 {
          path = Path(
            roundedRect: CGRect(x: x, y: y, width: r, height: b),
            cornerSize: CGSize(width: min(f(23), r / 2), height: min(f(23), b / 2)))
        } else {
          path = Path(ellipseIn: CGRect(x: x - r, y: y - b, width: r * 2, height: b * 2))
        }
        func ink(_ i: Int) -> GraphicsContext.Shading {
          let rgb = max(0, Int(row[i]))
          return .color(
            Color(
              .sRGB, red: Double(rgb >> 16) / 255, green: Double(rgb >> 8 & 255) / 255,
              blue: Double(rgb & 255) / 255, opacity: Double(row[i + 1])))
        }
        if row[11] != -1 && row[12] > 0 {
          c.blendMode = row[11] == -2 ? .destinationOut : .normal
          c.fill(path, with: ink(11), style: FillStyle(eoFill: row[18] == 1))
        }
        if row[13] != -1 && row[14] > 0 && row[15] > 0 {
          c.blendMode = row[13] == -2 ? .destinationOut : .normal
          c.stroke(
            path, with: ink(13),
            style: StrokeStyle(
              lineWidth: f(15),
              lineCap: [.butt, .round, .square][Int(row[16])],
              lineJoin: [.miter, .round, .bevel][Int(row[17])],
              miterLimit: f(22), dash: row[19] + row[20] > 0 ? [f(19), f(20)] : [], dashPhase: f(21)))
        }
      }
    }
    render(context, paths.indices)
    return wake
  }
}
