// Produce a complete .iconset with resolution-independent Core Graphics drawing.
// Run with "xcrun swift scripts/icon.swift /path/to/LumaDesk.iconset".
import CoreGraphics
import Foundation
import ImageIO

guard CommandLine.arguments.count == 2 else {
    fputs("Usage: swift icon.swift LumaDesk.iconset\n", stderr)
    exit(2)
}
let output = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
try FileManager.default.createDirectory(at: output, withIntermediateDirectories: true)
let srgb = CGColorSpace(name: CGColorSpace.sRGB)!

func rgb(_ hex: Int, _ alpha: CGFloat = 1) -> CGColor {
    let channels = [16, 8, 0].map { CGFloat((hex >> $0) & 255) / 255 }
    return CGColor(colorSpace: srgb, components: channels + [alpha])!
}

func round(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat, _ r: CGFloat) -> CGPath {
    CGPath(roundedRect: CGRect(x: x, y: y, width: w, height: h),
           cornerWidth: r, cornerHeight: r, transform: nil)
}

// A continuous transition from straight edges to corners at the icon grid.
func tile() -> CGPath {
    let path = CGMutablePath()
    path.move(to: CGPoint(x: 512, y: 924))
    for i in 0..<4 {
        let t = CGAffineTransform(translationX: 512, y: 512)
            .rotated(by: -.pi / 2 * CGFloat(i))
        path.addLine(to: CGPoint(x: 119, y: 412), transform: t)
        path.addCurve(to: CGPoint(x: 356, y: 356),
                      control1: CGPoint(x: 235, y: 412),
                      control2: CGPoint(x: 300, y: 410), transform: t)
        path.addCurve(to: CGPoint(x: 412, y: 119),
                      control1: CGPoint(x: 410, y: 300),
                      control2: CGPoint(x: 412, y: 235), transform: t)
    }
    path.closeSubpath()
    return path
}

func draw(_ pixels: Int) -> CGImage {
    let context = CGContext(data: nil, width: pixels, height: pixels, bitsPerComponent: 8,
                            bytesPerRow: 0, space: srgb,
                            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    let scale = CGFloat(pixels) / 1024
    context.scaleBy(x: scale, y: scale)
    func gradient(_ path: CGPath, _ colors: [CGColor], _ start: CGPoint, _ end: CGPoint) {
        context.saveGState()
        context.addPath(path)
        context.clip()
        let shading = CGGradient(colorsSpace: srgb, colors: colors as CFArray, locations: nil)!
        context.drawLinearGradient(shading, start: start, end: end,
                                   options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
        context.restoreGState()
    }
    func shadow(_ shape: CGPath, color: CGColor, drop: CGFloat, blur: CGFloat) {
        context.saveGState()
        context.setFillColor(color)
        context.setShadow(offset: CGSize(width: 0, height: -drop * scale),
                          blur: blur * scale, color: color)
        context.addPath(shape)
        context.fillPath()
        context.restoreGState()
    }

    let base = tile()
    shadow(base, color: rgb(0x021A27, 0.34), drop: 14, blur: 27)
    gradient(base, [rgb(0x22A9AA), rgb(0x086373), rgb(0x022A41)],
             CGPoint(x: 340, y: 940), CGPoint(x: 675, y: 122))
    context.saveGState()
    context.addPath(base)
    context.clip()
    context.addPath(base)
    context.setLineWidth(8)
    context.setStrokeColor(rgb(0xA9FFF4, 0.25))
    context.strokePath()
    context.restoreGState()

    let housing = round(199, 336, 626, 436, 68)
    let foot = round(379, 237, 266, 42, 21)
    let stand = round(458, 250, 108, 117, 7)
    shadow(foot, color: rgb(0x042838, 0.58), drop: 10, blur: 20)
    gradient(stand, [rgb(0xD8FFF8), rgb(0x77B7C2)], CGPoint(x: 512, y: 265), CGPoint(x: 512, y: 335))
    gradient(foot, [rgb(0xFBFFFF), rgb(0xBAE5EF)], CGPoint(x: 512, y: 274), CGPoint(x: 512, y: 236))
    shadow(housing, color: rgb(0x001F2F, 0.55), drop: 20, blur: 35)
    gradient(housing, [rgb(0xFFFFFF), rgb(0xDAFBFC)], CGPoint(x: 265, y: 772), CGPoint(x: 675, y: 336))

    let inset: CGFloat = pixels <= 32 ? 49 : 36
    let screen = round(199 + inset, 336 + inset, 626 - 2 * inset, 436 - 2 * inset, 68 - inset)
    context.addPath(screen)
    context.clip()
    gradient(screen, [rgb(0x084462), rgb(0x109399), rgb(0x74EEE0)],
             CGPoint(x: 514, y: 736), CGPoint(x: 514, y: 366))
    let solar = CGPath(ellipseIn: CGRect(x: 560, y: 548, width: 133, height: 133), transform: nil)
    shadow(solar, color: rgb(0xFFE16B, 0.35), drop: 0, blur: 54)
    gradient(solar, [rgb(0xFFF899), rgb(0xFFAF46)], CGPoint(x: 614, y: 677), CGPoint(x: 625, y: 559))

    func ridge(_ points: [(CGFloat, CGFloat)]) -> CGPath {
        let path = CGMutablePath()
        path.move(to: CGPoint(x: 186, y: 315))
        for (x, y) in points {
            path.addLine(to: CGPoint(x: x, y: y))
        }
        path.addLine(to: CGPoint(x: 850, y: 315))
        path.closeSubpath()
        return path
    }
    let back = ridge([(192, 464), (389, 651), (516, 538), (551, 566), (841, 382)])
    gradient(back, [rgb(0xB0FFDF), rgb(0x25BFA6)],
             CGPoint(x: 395, y: 638), CGPoint(x: 473, y: 398))
    let middle = ridge([(191, 356), (421, 485), (492, 454), (722, 599), (850, 527)])
    gradient(middle, [rgb(0x6AEADF), rgb(0x0887A1)],
             CGPoint(x: 661, y: 587), CGPoint(x: 467, y: 352))
    let front = ridge([(185, 530), (401, 428), (520, 486), (636, 439), (843, 517)])
    gradient(front, [rgb(0x138DB5), rgb(0x0D436E)],
             CGPoint(x: 413, y: 497), CGPoint(x: 562, y: 353))
    return context.makeImage()!
}

for size in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let suffix = scale == 2 ? "@2x" : ""
        let file = output.appendingPathComponent("icon_\(size)x\(size)\(suffix).png")
        guard let dest = CGImageDestinationCreateWithURL(file as CFURL, "public.png" as CFString, 1, nil) else {
            fatalError("Cannot create \(file.lastPathComponent)")
        }
        CGImageDestinationAddImage(dest, draw(size * scale), nil)
        if !CGImageDestinationFinalize(dest) { fatalError("Cannot write \(file.lastPathComponent)") }
    }
}
