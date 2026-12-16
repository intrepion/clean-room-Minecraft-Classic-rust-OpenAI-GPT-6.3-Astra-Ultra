import SwiftUI

@main
struct WindkilnApp: App {
    var body: some Scene {
        WindowGroup { GardenView() }
    }
}

private let materials = [
    "Grass", "Clay", "Stone", "Wood", "Leaves", "Plank", "Glass", "Water",
    "Lamp", "Copper", "Turbine", "Flower", "Sand", "Brick", "Canvas", "Blossom"
]
private let ink = Color(red: 0.12, green: 0.23, blue: 0.28)
private let paper = Color(red: 1, green: 0.96, blue: 0.85)
private let mint = Color(red: 0.27, green: 0.83, blue: 0.70)

private struct GameKey: ViewModifier {
    var color = paper

    func body(content: Content) -> some View {
        content.font(.system(.body, design: .rounded, weight: .heavy))
            .foregroundStyle(ink)
            .padding(.horizontal, 13)
            .frame(minWidth: 46, minHeight: 46)
            .background(color, in: RoundedRectangle(cornerRadius: 13))
            .overlay(RoundedRectangle(cornerRadius: 13).stroke(ink, lineWidth: 2))
            .shadow(color: ink, radius: 0, y: 3)
    }
}

struct GardenView: View {
    @Environment(\.scenePhase) private var phase
    @StateObject private var garden = Garden()
    @State private var previous = CGSize.zero
    @State private var paused = false

    var body: some View {
        ZStack {
            GameSurface(garden: garden)
                .ignoresSafeArea()
                .contentShape(Rectangle())
                .gesture(look)
            Image(systemName: "plus").font(.title2.bold())
                .foregroundStyle(.white).shadow(color: ink, radius: 1).allowsHitTesting(false)
            VStack {
                HStack(spacing: 10) {
                    Button { paused = true } label: {
                        Image(systemName: "pause.fill").modifier(GameKey())
                    }.accessibilityLabel("Pause")
                    palette
                    Spacer()
                    Button { garden.action(19) } label: {
                        Text(garden.flying ? "Land" : "Fly").modifier(GameKey())
                    }
                }
                Text(garden.warning ?? "\(garden.lamps) lamps lit")
                    .font(.callout.bold()).foregroundStyle(.white)
                    .padding(8).background(ink.opacity(0.8), in: Capsule())
                Spacer()
                HStack(alignment: .bottom) {
                    movement
                    Spacer()
                    VStack(spacing: 12) {
                        HStack { lift(1, "arrow.up", "Jump or fly up"); lift(-1, "arrow.down", "Fly down") }
                        HStack {
                            edit(17, "minus", "Remove", paper)
                            edit(18, "plus", "Place", mint)
                        }
                    }
                }
            }.padding(16)
        }
        .onChange(of: phase, initial: true) { _, _ in updateActivity() }
        .onChange(of: paused) { _, _ in updateActivity() }
        .sheet(isPresented: $paused) {
            VStack(spacing: 20) {
                Text("Windkiln").font(.largeTitle.bold())
                Text("Cross the bridge. Fill the gap in the copper line to light the lamps.")
                    .multilineTextAlignment(.center)
                Button("Resume") { paused = false }.modifier(GameKey(color: mint))
                HStack {
                    Button("Undo") { garden.action(21); paused = false }
                    Button("Redo") { garden.action(22); paused = false }
                    Button("Respawn") { garden.action(20); paused = false }
                }.font(.headline)
            }
            .padding()
            .presentationDetents([.medium, .large])
        }
    }

    private func updateActivity() {
        garden.resume(phase == .active && !paused)
    }

    private var look: some Gesture {
        DragGesture(minimumDistance: 1)
            .onChanged { value in
                garden.look(x: value.translation.width - previous.width,
                            y: value.translation.height - previous.height)
                previous = value.translation
            }
            .onEnded { _ in previous = .zero }
    }

    private var movement: some View {
        Circle().fill(ink.opacity(0.72)).frame(width: 112, height: 112)
            .overlay {
                Circle().fill(paper).frame(width: 48, height: 48)
                    .offset(x: CGFloat(garden.stick.right) * 30, y: -CGFloat(garden.stick.forward) * 30)
            }
            .contentShape(Circle()).accessibilityLabel("Move")
            .gesture(DragGesture(minimumDistance: 0)
                .onChanged { value in
                    garden.stick.drag(x: Float(value.location.x - 56),
                                      y: Float(value.location.y - 56), radius: 30)
                }
                .onEnded { _ in garden.stick.reset() })
    }

    private var palette: some View {
        Menu {
            ForEach(materials.indices, id: \.self) { i in
                Button(materials[i]) { garden.action(i + 1) }
            }
        } label: {
            Text(materials[garden.material - 1]).modifier(GameKey())
        }
    }

    private func lift(_ direction: Float, _ icon: String, _ name: String) -> some View {
        Image(systemName: icon).modifier(GameKey())
            .accessibilityLabel(name)
            .gesture(DragGesture(minimumDistance: 0)
                .onChanged { _ in garden.vertical = direction }
                .onEnded { _ in garden.vertical = 0 })
    }

    private func edit(_ command: Int, _ icon: String, _ name: String, _ color: Color) -> some View {
        Button { garden.action(command) } label: {
            Image(systemName: icon).modifier(GameKey(color: color))
        }.accessibilityLabel(name)
    }
}
