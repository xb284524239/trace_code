use itoa::Buffer;
use rand::Rng;
use rand::rngs::ThreadRng;
use rand::seq::SliceRandom;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_SEQUENCE: u128 = 999; // 3位序列最大为999
const EPOCH_MILLIS: u128 = 1735689600000; // 2025-01-01 00:00:00 UTC的Unix时间戳（毫秒）
const CHECKSUM_MAPPING: [u32; 10] = [7, 1, 2, 8, 9, 6, 3, 5, 4, 0]; // 校验码映射表, 0-9的校验码映射，基于加权求和算法
const CHECKSUM_WEIGHTS: [u32; 39] = [
    6, 2, 5, 9, 5, 6, 4, 7, 5, 8, 6, 3, 2, 3, 8, 2, 5, 1, 5, 1, 8, 4, 7, 3, 7, 2, 6, 9, 3, 4, 7, 1, 4, 4, 6, 2, 3, 8, 7,
]; // 校验码权重数组, u128::MAX.to_string().len() == 39

/// 20位无符号数字生成器（单线程版，毫秒级时间戳+3位序列）
/// 结构：4位分类ID + 3位增长序列 + 12位毫秒时间戳 + 1位校验码
pub struct TraceCode {
    sequence: u128,       // 3位增长序列（0-999）
    last_timestamp: u128, // 上次生成ID的时间戳（毫秒）
    max_sequence: u128,   // 最大序列值
    epoch_millis: u128,   // 纪元时间：2025-01-01 00:00:00 UTC（毫秒）
    rng: ThreadRng,       // 随机数生成器
}

impl Default for TraceCode {
    fn default() -> Self {
        Self::new()
    }
}

impl TraceCode {
    pub fn new() -> Self {
        Self {
            sequence: 0,
            last_timestamp: 0,          // 上次生成ID的时间戳（毫秒）
            max_sequence: MAX_SEQUENCE, // 3位序列最大为999
            epoch_millis: EPOCH_MILLIS, // 2025-01-01 00:00:00 UTC的Unix时间戳（毫秒）
            rng: rand::rng(),
        }
    }

    pub fn one_id(&mut self, category: u128) -> u128 {
        let timestamp = self.current_millis();
        if timestamp == self.last_timestamp {
            self.sequence += self.rng.random_range(1..=2);
            // self.sequence += 1; // 在同一毫秒内生成ID时，序列号递增
            if self.sequence > self.max_sequence {
                self.sequence = 1;
                self.last_timestamp = self.til_next_millis();
            }
        } else if timestamp > self.last_timestamp {
            self.sequence = 1;
            self.last_timestamp = timestamp;
        } else {
            panic!(
                "Clock moved backwards. Refusing to generate id for {} milliseconds",
                self.last_timestamp - timestamp
            );
        }
        // 生成20位ID：分类ID * 10^16 + 序列 * 10^13 + 时间戳 * 10 + 校验码
        let id = category * 10_000_000_000_000_000 + self.sequence * 10_000_000_000_000 + self.last_timestamp * 10;
        id + (self.checksum(id) as u128)
    }

    pub fn some_id(&mut self, category: u128, count: u32) -> Vec<u128> {
        let mut vec = (0..count).map(|_| self.one_id(category)).collect::<Vec<u128>>();
        vec.shuffle(&mut self.rng); // 打乱顺序
        vec
    }

    pub fn dump(&mut self, category: u128, count: u32, file_path: impl AsRef<Path>) {
        let mut itoa = Buffer::new(); // 创建 itoa 格式化器
        // 使用自定义缓冲区大小创建BufWriter
        let mut writer = BufWriter::with_capacity(64 * 1024, File::create(file_path).unwrap());

        // 计算总批次和最后一批的大小
        const STEP: u32 = 50_000;
        let total_batches = count.div_ceil(STEP); // 向上取整计算总批次
        for batch in 0..total_batches {
            // 确定当前批次的大小（最后一批可能是余数）
            let current_size = if batch < total_batches - 1 {
                STEP
            } else {
                count - (total_batches - 1) * STEP // 计算最后一批的大小
            };
            // 生成当前批次的ID并写入
            for id in self.some_id(category, current_size) {
                writer.write_all(itoa.format(id).as_bytes()).unwrap(); // 写入 ID 并换行
                writer.write_all(b"\n").unwrap();
            }
        }
        writer.flush().unwrap();
    }

    pub fn dump_async(&mut self, category: u128, count: u32, file_path: impl AsRef<Path>) {
        let (tx, rx) = mpsc::channel();
        let file_path = file_path.as_ref().to_path_buf();
        thread::spawn(move || {
            let mut itoa = Buffer::new(); // 创建 itoa 格式化器
            // // 使用自定义缓冲区大小创建BufWriter
            let mut writer = BufWriter::with_capacity(64 * 1024, File::create(file_path).unwrap());
            while let Ok(codes) = rx.recv() {
                // 从主线程接收生成的 ID 并写入文件中
                for id in codes {
                    writer.write_all(itoa.format(id).as_bytes()).unwrap(); // 写入 ID 并换行
                    writer.write_all(b"\n").unwrap();
                }
            }
        });

        // 计算总批次和最后一批的大小
        const STEP: u32 = 50_000;
        let total_batches = count.div_ceil(STEP); // 向上取整计算总批次
        for batch in 0..total_batches {
            // 确定当前批次的大小（最后一批可能是余数）
            let current_size = if batch < total_batches - 1 {
                STEP
            } else {
                count - (total_batches - 1) * STEP // 计算最后一批的大小
            };
            // 生成当前批次的ID并推送给子线程
            tx.send(self.some_id(category, current_size)).unwrap();
        }
    }

    /// 获取当前时间的毫秒数
    fn current_millis(&self) -> u128 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() - self.epoch_millis
    }

    /// 循环等待直至获取到新的毫秒时间戳
    /// 确保生成的时间戳总是向前移动的，即使在相同的毫秒内请求多个ID时也能保持唯一性。
    fn til_next_millis(&self) -> u128 {
        loop {
            let timestamp = self.current_millis();
            if timestamp > self.last_timestamp {
                return timestamp; // 满足条件直接返回
            }
            thread::sleep(Duration::from_micros(50)); // 等待50微秒后再次检查
        }
    }

    /// 计算校验码（基于加权求和算法）
    fn checksum(&self, mut id: u128) -> u32 {
        let mut sum: u32 = 0;
        let mut idx = 0;
        while id > 0 {
            sum += ((id % 10) as u32) * CHECKSUM_WEIGHTS[idx];
            id /= 10;
            idx += 1;
        }
        CHECKSUM_MAPPING[(sum % 10) as usize]
    }

    // 验证20位数字的有效性
    pub fn valid(&self, text: &str) -> bool {
        if text.len() != 20 || text.chars().any(|c| !c.is_ascii_digit()) {
            return false;
        }
        let code = text.parse::<u128>().unwrap();
        if (code % 10) as u32 == self.checksum(code / 10 * 10) {
            return true;
        }
        false
    }
}
