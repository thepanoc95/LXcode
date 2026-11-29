import SwiftUI

//  LXcode language showcase
//  A small SwiftUI surface used to exercise the Swift editor mode.

@main
struct ShowcaseApp: App {
    @State private var isReady = true

    var body: some Scene {
        WindowGroup("Showcase") {
            ContentView(isReady: isReady)
        }
    }
}

struct ContentView: View {
    let isReady: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("LXcode")
                .font(.largeTitle.weight(.semibold))
            Text(isReady ? "Ready to build" : "Waiting")
                .foregroundStyle(.secondary)

            Button("Run") {
                print("Hello from Swift")
            }
        }
        .padding(24)
    }
}
