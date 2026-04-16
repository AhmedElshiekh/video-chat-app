pub struct BitrateController {
    current_bitrate: u32,
    max_bitrate: u32,
    min_bitrate: u32,
}

impl BitrateController {
    pub fn new() -> Self {
        Self {
            current_bitrate: 1_500_000, // 1.5 Mbps كبداية
            max_bitrate: 4_000_000,     // 4 Mbps كحد أقصى (720p/1080p)
            min_bitrate: 300_000,       // 300 Kbps كحد أدنى (عند ضعف الشبكة)
        }
    }

    // دالة لاتخاذ قرار بتغيير الجودة بناءً على زمن الاستجابة (Latency)
    pub fn adjust_quality(&mut self, rtt_ms: u64) -> u32 {
        if rtt_ms > 300 {
            // الشبكة ضعيفة، نقلل الجودة بنسبة 30%
            self.current_bitrate = (self.current_bitrate as f32 * 0.7) as u32;
        } else if rtt_ms < 100 && self.current_bitrate < self.max_bitrate {
            // الشبكة ممتازة، نزيد الجودة بنسبة 20%
            self.current_bitrate = (self.current_bitrate as f32 * 1.2) as u32;
        }
        
        // التأكد من البقاء ضمن الحدود
        self.current_bitrate = self.current_bitrate.clamp(self.min_bitrate, self.max_bitrate);
        self.current_bitrate
    }
}
