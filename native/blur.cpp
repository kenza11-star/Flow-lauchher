#include <stdint.h>

namespace {

void pass(const uint32_t* src, uint32_t* dst, int w, int h, int r, bool horiz) {
    const int len = horiz ? w : h;
    const int lines = horiz ? h : w;
    const int step = horiz ? 1 : w;
    const int div = 2 * r + 1;
    for (int l = 0; l < lines; ++l) {
        const int base = horiz ? l * w : l;
        auto at = [&](int i) { return src[base + (i < 0 ? 0 : i >= len ? len - 1 : i) * step]; };
        int a = 0, red = 0, g = 0, b = 0;
        for (int i = -r; i <= r; ++i) {
            const uint32_t v = at(i);
            a += v >> 24; red += (v >> 16) & 255; g += (v >> 8) & 255; b += v & 255;
        }
        for (int i = 0; i < len; ++i) {
            dst[base + i * step] = (uint32_t(a / div) << 24) | (uint32_t(red / div) << 16) |
                                   (uint32_t(g / div) << 8) | uint32_t(b / div);
            const uint32_t add = at(i + r + 1), rem = at(i - r);
            a += int(add >> 24) - int(rem >> 24);
            red += int((add >> 16) & 255) - int((rem >> 16) & 255);
            g += int((add >> 8) & 255) - int((rem >> 8) & 255);
            b += int(add & 255) - int(rem & 255);
        }
    }
}

}

extern "C" void flow_box_blur(uint32_t* px, uint32_t* tmp, int w, int h, int r, int passes) {
    for (int i = 0; i < passes; ++i) {
        pass(px, tmp, w, h, r, true);
        pass(tmp, px, w, h, r, false);
    }
}
