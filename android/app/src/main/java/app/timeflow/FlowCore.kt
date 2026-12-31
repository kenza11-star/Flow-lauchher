package app.timeflow

object FlowCore {
    init { System.loadLibrary("flowcore") }

    external fun aggregate(
        kinds: IntArray, times: LongArray, pkgs: IntArray, classes: IntArray,
        countable: BooleanArray, bounds: LongArray, need: Int, from: Long, now: Long
    ): LongArray?
}
