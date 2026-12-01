// 形状布尔：读两个多边形（JSON），输出布尔结果的多边形点列表。
//
// 输入：stdin 收到 {"op":"union|intersect|subtract|subtract_reverse","a":[[x,y],...],"b":[[x,y],...]}
// 输出：stdout 输出 {"points":[[x,y],...]}，或 {"error":"..."}
import CoreGraphics
import Foundation

struct Input: Codable {
    let op: String
    let a: [[Double]]
    let b: [[Double]]
}

struct Output: Codable {
    let points: [[Double]]?
    let error: String?
}

func makePath(_ pts: [[Double]]) -> CGPath? {
    guard pts.count >= 3 else { return nil }
    let path = CGMutablePath()
    path.move(to: CGPoint(x: pts[0][0], y: pts[0][1]))
    for p in pts.dropFirst() {
        path.addLine(to: CGPoint(x: p[0], y: p[1]))
    }
    path.closeSubpath()
    return path
}

func points(from path: CGPath) -> [[Double]] {
    var out: [[Double]] = []
    path.applyWithBlock { elementPtr in
        let e = elementPtr.pointee
        switch e.type {
        case .moveToPoint, .addLineToPoint:
            out.append([Double(e.points[0].x), Double(e.points[0].y)])
        case .addQuadCurveToPoint:
            out.append([Double(e.points[1].x), Double(e.points[1].y)])
        case .addCurveToPoint:
            out.append([Double(e.points[2].x), Double(e.points[2].y)])
        case .closeSubpath:
            break
        @unknown default:
            break
        }
    }
    return out
}

let data = FileHandle.standardInput.readDataToEndOfFile()
let decoder = JSONDecoder()
let encoder = JSONEncoder()
func emit(_ o: Output) -> Never {
    if let d = try? encoder.encode(o), let s = String(data: d, encoding: .utf8) {
        print(s)
    } else {
        print("{\"error\":\"encode failed\"}")
    }
    exit(0)
}

guard let input = try? decoder.decode(Input.self, from: data) else {
    emit(Output(points: nil, error: "输入不是合法 JSON（需要 op/a/b）"))
}
guard let pa = makePath(input.a) else { emit(Output(points: nil, error: "形状 A 点数不足 3")) }
guard let pb = makePath(input.b) else { emit(Output(points: nil, error: "形状 B 点数不足 3")) }

if #available(macOS 13.0, *) {
    var result = pa
    switch input.op {
    case "union": result = pa.union(pb)
    case "intersect": result = pa.intersection(pb)
    case "subtract": result = pa.subtracting(pb)
    case "subtract_reverse": result = pb.subtracting(pa)
    default:
        emit(Output(points: nil, error: "未知操作：\(input.op)"))
        exit(0)
    }
    let pts = points(from: result)
    if pts.count < 3 { emit(Output(points: nil, error: "结果为空（两个形状没有重叠）")) }
    emit(Output(points: pts, error: nil))
} else {
    emit(Output(points: nil, error: "需要 macOS 13+"))
}
