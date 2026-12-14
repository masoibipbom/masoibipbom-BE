//! Phân trang dạng limit/offset với giới hạn an toàn.

use super::ValidationError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    limit: u32,
    offset: u32,
}

impl Page {
    pub const DEFAULT_LIMIT: u32 = 20;
    pub const MAX_LIMIT: u32 = 100;

    pub fn new(limit: Option<u32>, offset: Option<u32>) -> Result<Self, ValidationError> {
        let limit = limit.unwrap_or(Self::DEFAULT_LIMIT);
        if !(1..=Self::MAX_LIMIT).contains(&limit) {
            return Err(ValidationError::PageLimitOutOfRange {
                max: Self::MAX_LIMIT,
            });
        }
        Ok(Self {
            limit,
            offset: offset.unwrap_or(0),
        })
    }

    pub fn limit(self) -> u32 {
        self.limit
    }

    pub fn offset(self) -> u32 {
        self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let page = Page::new(None, None).expect("hợp lệ");
        assert_eq!((page.limit(), page.offset()), (Page::DEFAULT_LIMIT, 0));
    }

    #[test]
    fn limit_bounds() {
        assert!(Page::new(Some(1), Some(5)).is_ok());
        assert!(Page::new(Some(Page::MAX_LIMIT), None).is_ok());
        assert!(Page::new(Some(0), None).is_err());
        assert!(Page::new(Some(Page::MAX_LIMIT + 1), None).is_err());
    }
}
