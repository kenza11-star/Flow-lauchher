package app.timeflow

object FlowPix {
    init { System.loadLibrary("flowpix") }

    external fun blur(px: IntArray, w: Int, h: Int, r: Int, passes: Int): Boolean
    external fun lumaSum(px: IntArray): Long
    external fun countAlphaAbove(px: IntArray, min: Int): Int
}
