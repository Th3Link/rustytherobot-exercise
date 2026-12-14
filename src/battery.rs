use thiserror::Error;

unsafe extern "C" {
    fn battery_mv(channel: u32) -> i32;
}

#[derive(Debug, Error)]
#[error("battery gauge failed with code {0}")]
pub struct BatteryError(i32);

pub fn millivolts(channel: u32) -> Result<u32, BatteryError> {
    let raw = unsafe { battery_mv(channel) };
    u32::try_from(raw).map_err(|_| BatteryError(raw))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_millivolts() {
        assert_eq!(millivolts(0).unwrap(), 1000);
    }

    #[test]
    fn test_millivolts_ch2() {
        assert_eq!(millivolts(2).unwrap_err().0, -5);
    }

    #[test]
    fn test_millivolts_chgt3() {
        for i in 4..100 {
            assert_eq!(millivolts(i).unwrap_err().0, -2);
        }
    }
}
