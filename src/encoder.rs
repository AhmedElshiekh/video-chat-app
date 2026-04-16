// src/encoder.rs
pub struct VideoSettings {
    pub width: u32,
    pub height: u32,
    pub bitrate: u32, // هنا نتحكم في سحب النت
}

impl VideoSettings {
    // دالة لتقليل الجودة فوراً إذا كان النت ضعيفاً
    pub fn low_quality() -> Self {
        Self { width: 480, height: 360, bitrate: 500_000 }
    }
}

pub fn compress_frame(frame: Vec<u8>, settings: &VideoSettings) -> Vec<u8> {
    // هنا نضع منطق ضغط الصورة (مثلاً تحويلها لـ JPEG مضغوط أو H264)
    // في البداية سنستخدم ضغط بسيط للتجربة
    frame // حالياً سنعيدها كما هي حتى نربط مكتبة FFmpeg
}
