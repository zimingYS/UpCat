//! 图形验证码领域规则（纯函数）：字符集、答案生成、大小写归一化与格式校验。
//!
//! 安全约束：
//! - 字符集剔除易混字符 `0`/`O`/`1`/`I`，降低人工误读。
//! - 答案生成后一律经 [`normalize_code`] 归一化（`trim` + 小写）后再存储/比对，比对大小写不敏感。
//! - 本模块不涉及 IO、缓存或绘制，便于独立单测。

use rand::Rng;

/// 答案字符集：大写字母 + 数字，剔除 `0`/`O`/`1`/`I`，共 32 个字符。
pub const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// 验证码长度下限。
pub const MIN_LENGTH: usize = 4;
/// 验证码长度上限。
pub const MAX_LENGTH: usize = 6;

/// 从 [`CHARSET`] 随机生成指定长度的答案。
pub fn generate_answer<R>(length: usize, rng: &mut R) -> String
where
    R: Rng,
{
    (0..length)
        .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
        .collect()
}

/// 归一化验证码文本：去除首尾空白并转为小写（大小写不敏感）。
pub fn normalize_code(input: &str) -> String {
    input.trim().to_lowercase()
}

/// 校验文本（归一化后）长度是否为 `length` 且每个字符都在 [`CHARSET`] 内。
pub fn is_valid_code(code: &str, length: usize) -> bool {
    let normalized = normalize_code(code);
    let mut count = 0usize;
    for ch in normalized.chars() {
        if !ch.is_ascii() || !CHARSET.contains(&(ch.to_ascii_uppercase() as u8)) {
            return false;
        }
        count += 1;
    }
    count == length
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rng;

    #[test]
    fn charset_excludes_confusable_characters() {
        // 剔除易混字符 0 / O / 1 / I。
        for confusable in [b'0', b'O', b'1', b'I'] {
            assert!(
                !CHARSET.contains(&confusable),
                "字符集不应包含易混字符 {}",
                confusable as char
            );
        }
        // 32 字符，且均为可印刷的 ASCII 字母/数字。
        assert_eq!(CHARSET.len(), 32);
        assert!(
            CHARSET
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() && !byte.is_ascii_lowercase())
        );
    }

    #[test]
    fn generate_answer_has_requested_length_and_valid_characters() {
        let mut rng = rng();
        for length in MIN_LENGTH..=MAX_LENGTH {
            let answer = generate_answer(length, &mut rng);
            assert_eq!(answer.chars().count(), length);
            assert!(is_valid_code(&answer, length));
            for ch in answer.chars() {
                assert!(CHARSET.contains(&(ch as u8)), "答案字符 {ch} 不在字符集内");
            }
        }
    }

    #[test]
    fn generate_answer_varies_between_draws() {
        let mut rng = rng();
        let first = generate_answer(6, &mut rng);
        let second = generate_answer(6, &mut rng);
        // 6 位字符来自 32 字符集，两次相同概率极低；不相等即证明存在随机性。
        assert_ne!(first, second);
    }

    #[test]
    fn normalize_code_trims_and_lowercases() {
        assert_eq!(normalize_code("  AbC2 "), "abc2");
        assert_eq!(normalize_code(""), "");
        assert_eq!(normalize_code("a1").to_lowercase(), "a1");
    }

    #[test]
    fn is_valid_code_rejects_wrong_length_or_characters() {
        assert!(is_valid_code("abcd", 4));
        assert!(is_valid_code("  ABCD ", 4));
        // 长度不符。
        assert!(!is_valid_code("abc", 4));
        assert!(!is_valid_code("abcde", 4));
        // 含字符集外字符（0 / O / 1 / I）或非 ASCII。
        assert!(!is_valid_code("a0cd", 4));
        assert!(!is_valid_code("o1cd", 4));
        assert!(!is_valid_code("中文ab", 4));
        assert!(!is_valid_code("", 4));
    }
}
