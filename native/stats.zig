export fn flow_luma_sum(px: [*]const u32, n: usize) u64 {
    var sum: u64 = 0;
    for (px[0..n]) |v| {
        sum += ((v >> 16) & 255) * 299 + ((v >> 8) & 255) * 587 + (v & 255) * 114;
    }
    return sum;
}

export fn flow_count_alpha_above(px: [*]const u32, n: usize, min: u32) usize {
    var count: usize = 0;
    for (px[0..n]) |v| {
        if ((v >> 24) > min) count += 1;
    }
    return count;
}

test "luma and alpha" {
    const std = @import("std");
    const px = [_]u32{ 0xFF000000, 0x10FFFFFF };
    try std.testing.expectEqual(@as(u64, 255000), flow_luma_sum(&px, px.len));
    try std.testing.expectEqual(@as(usize, 1), flow_count_alpha_above(&px, px.len, 24));
}
