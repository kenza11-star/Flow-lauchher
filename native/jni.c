#include <jni.h>
#include <stdint.h>
#include <stdlib.h>

void flow_box_blur(uint32_t* px, uint32_t* tmp, int w, int h, int r, int passes);
uint64_t flow_luma_sum(const uint32_t* px, size_t n);
size_t flow_count_alpha_above(const uint32_t* px, size_t n, uint32_t min);

JNIEXPORT jboolean JNICALL Java_app_timeflow_FlowPix_blur(JNIEnv* env, jobject self, jintArray array, jint w, jint h, jint r, jint passes) {
    (void)self;
    const jsize n = (*env)->GetArrayLength(env, array);
    if (w <= 0 || h <= 0 || r < 0 || (int64_t)w * h != n) return JNI_FALSE;
    uint32_t* tmp = malloc((size_t)n * sizeof *tmp);
    if (!tmp) return JNI_FALSE;
    jint* px = (*env)->GetIntArrayElements(env, array, NULL);
    if (px) {
        flow_box_blur((uint32_t*)px, tmp, w, h, r, passes);
        (*env)->ReleaseIntArrayElements(env, array, px, 0);
    }
    free(tmp);
    return px ? JNI_TRUE : JNI_FALSE;
}

JNIEXPORT jlong JNICALL Java_app_timeflow_FlowPix_lumaSum(JNIEnv* env, jobject self, jintArray array) {
    (void)self;
    const jsize n = (*env)->GetArrayLength(env, array);
    jint* px = (*env)->GetIntArrayElements(env, array, NULL);
    if (!px) return 0;
    const uint64_t sum = flow_luma_sum((const uint32_t*)px, (size_t)n);
    (*env)->ReleaseIntArrayElements(env, array, px, JNI_ABORT);
    return (jlong)sum;
}

JNIEXPORT jint JNICALL Java_app_timeflow_FlowPix_countAlphaAbove(JNIEnv* env, jobject self, jintArray array, jint min) {
    (void)self;
    const jsize n = (*env)->GetArrayLength(env, array);
    jint* px = (*env)->GetIntArrayElements(env, array, NULL);
    if (!px) return 0;
    const size_t count = flow_count_alpha_above((const uint32_t*)px, (size_t)n, (uint32_t)min);
    (*env)->ReleaseIntArrayElements(env, array, px, JNI_ABORT);
    return (jint)count;
}
