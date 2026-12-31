package app.timeflow

object FlowCore {
    init { System.loadLibrary("flowcore") }

    external fun cellFree(rects: IntArray, cols: Int, rows: Int, x: Int, y: Int, w: Int, h: Int): Boolean

    /** Hasil: y * cols + x, atau -1 bila penuh. */
    external fun findSpot(rects: IntArray, cols: Int, rows: Int, w: Int, h: Int, x: Int, y: Int, step: Int): Int

    external fun aggregate(
        kinds: IntArray, times: LongArray, pkgs: IntArray, classes: IntArray,
        countable: BooleanArray, bounds: LongArray, need: Int, from: Long, now: Long
    ): LongArray?
}
