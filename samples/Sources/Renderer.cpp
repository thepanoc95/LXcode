#include <algorithm>
#include <string>
#include <vector>

//  A tiny C++20 renderer model, used by the LXcode editor demo.

namespace lx {

enum class Backend { Software, Metal };

struct Frame {
    int width = 1280;
    int height = 800;
    std::vector<std::string> commands;

    [[nodiscard]] constexpr int pixels() const { return width * height; }
};

class Renderer final {
public:
    explicit Renderer(Backend backend) : backend_(backend) {}

    void submit(Frame &frame) {
        std::ranges::sort(frame.commands);
        frames_ += 1;
    }

    [[nodiscard]] std::size_t frames() const noexcept { return frames_; }

private:
    Backend backend_;
    std::size_t frames_ = 0;
};

}  // namespace lx
