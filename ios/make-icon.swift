// Builds Totipu's iOS app icon from the Android adaptive icon: the `aurora` gradient as the
// background, `totipu.png` as the foreground. An adaptive foreground keeps its subject inside the
// middle 66 % of the canvas, so it is drawn scaled up by 1.5 and centred, the way Android crops it.
//   swift ios/make-icon.swift <foreground.png> <out.png> <size>
import CoreGraphics
import Foundation
import ImageIO
import UniformTypeIdentifiers

let args = CommandLine.arguments
guard args.count == 4, let size = Int(args[3]) else {
    FileHandle.standardError.write("usage: make-icon.swift <foreground.png> <out.png> <size>\n".data(using: .utf8)!)
    exit(1)
}
let (fgPath, outPath) = (args[1], args[2])

guard let src = CGImageSourceCreateWithURL(URL(fileURLWithPath: fgPath) as CFURL, nil),
      let fg = CGImageSourceCreateImageAtIndex(src, 0, nil) else {
    FileHandle.standardError.write("cannot read \(fgPath)\n".data(using: .utf8)!)
    exit(1)
}

let space = CGColorSpaceCreateDeviceRGB()
guard let ctx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8,
                          bytesPerRow: 0, space: space,
                          bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue) else {
    FileHandle.standardError.write("cannot make the bitmap\n".data(using: .utf8)!)
    exit(1)
}

// aurora.xml: angle 270 = top to bottom, #071332 -> #356CEF -> #8B2E88.
func rgb(_ hex: UInt32) -> [CGFloat] {
    [CGFloat((hex >> 16) & 0xFF) / 255, CGFloat((hex >> 8) & 0xFF) / 255, CGFloat(hex & 0xFF) / 255, 1]
}
let stops: [CGFloat] = [0, 0.5, 1]
let components = rgb(0x8B2E88) + rgb(0x356CEF) + rgb(0x071332) // CG's origin is at the bottom
guard let gradient = CGGradient(colorSpace: space, colorComponents: components,
                                locations: stops, count: stops.count) else { exit(1) }
ctx.drawLinearGradient(gradient, start: CGPoint(x: 0, y: 0),
                       end: CGPoint(x: 0, y: CGFloat(size)), options: [])

// The adaptive foreground, scaled 1.5x and centred: its safe zone becomes the whole icon.
let side = CGFloat(size) * 1.5
let offset = (CGFloat(size) - side) / 2
ctx.interpolationQuality = .high
ctx.draw(fg, in: CGRect(x: offset, y: offset, width: side, height: side))

guard let image = ctx.makeImage(),
      let dest = CGImageDestinationCreateWithURL(URL(fileURLWithPath: outPath) as CFURL,
                                                 UTType.png.identifier as CFString, 1, nil) else {
    FileHandle.standardError.write("cannot write \(outPath)\n".data(using: .utf8)!)
    exit(1)
}
CGImageDestinationAddImage(dest, image, nil)
guard CGImageDestinationFinalize(dest) else { exit(1) }
