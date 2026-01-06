use super::{END, ESC, ESC_END, ESC_ESC};

#[derive(Debug)]
pub enum DecodeError {
    InvalidEscapeSequence,
    // NoEndByte,
    Io(std::io::Error),
}
impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DecodeError::InvalidEscapeSequence => write!(f, "Invalid escape sequence"),
            // DecodeError::NoEndByte => write!(f, "No end byte found"),
            DecodeError::Io(e) => write!(f, "IO error: {}", e),
        }
    }
}
impl From<std::io::Error> for DecodeError {
    fn from(e: std::io::Error) -> Self {
        DecodeError::Io(e)
    }
}
impl std::error::Error for DecodeError {}

#[derive(Default)]
pub struct State {
    in_escape: bool,
}

pub fn decode(
    input: &[u8],
    output: &mut Vec<u8>,
    state: &mut State,
) -> Result<(usize, bool), DecodeError> {
    let mut offset = 0;

    for (i, &byte) in input.iter().enumerate() {
        if state.in_escape {
            state.in_escape = false;
            match byte {
                ESC_END => output.push(END),
                ESC_ESC => output.push(ESC),
                _ => return Err(DecodeError::InvalidEscapeSequence),
            }
            offset = i + 1;
            continue;
        }

        match byte {
            END => {
                let chunk = &input[offset..i];
                output.extend_from_slice(chunk);
                // offset = i + 1;

                return Ok((i + 1, true));
            }
            ESC => {
                let chunk = &input[offset..i];
                output.extend_from_slice(chunk);
                offset = i + 1;

                state.in_escape = true;
            }
            _ => {}
        }
    }

    output.extend_from_slice(&input[offset..]);

    Ok((input.len(), false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_simple() {
        let input = [0x01, 0x02, 0x03];
        let mut state = State::default();
        let mut output = vec![];

        let (consumed, ended) = decode(&input, &mut output, &mut state).unwrap();
        assert!(!ended);
        assert_eq!(consumed, 3);
        assert_eq!(&output, &[0x01, 0x02, 0x03]);

        let input = [0x01, 0x02, 0x03, 0xC0];
        let mut state = State::default();
        let mut output = vec![];

        let (consumed, ended) = decode(&input, &mut output, &mut state).unwrap();
        assert!(ended);
        assert_eq!(consumed, 4);
        assert_eq!(&output, &[0x01, 0x02, 0x03]);
    }

    #[test]
    fn decode_multiple() {
        let input = [0x01, 0x02, 0xC0, 0x03, 0x04, 0xC0];
        let mut state = State::default();

        let mut output = vec![];
        let (consumed, ended) = decode(&input, &mut output, &mut state).unwrap();
        assert!(ended);
        assert_eq!(consumed, 3);
        assert_eq!(&output, &[0x01, 0x02]);

        output.clear();
        let (consumed, ended) = decode(&input[consumed..], &mut output, &mut state).unwrap();
        assert!(ended);
        assert_eq!(consumed, 3);
        assert_eq!(&output, &[0x03, 0x4]);
    }

    #[test]
    fn decode_esc() {
        let input = [0x01, 0x02, 0xDB, 0xDC, 0x03, 0xC0];
        let mut state = State::default();
        let mut output = vec![];

        let (consumed, ended) = decode(&input, &mut output, &mut state).unwrap();
        assert!(ended);
        assert_eq!(consumed, 6);
        assert_eq!(&output, &[0x01, 0x02, 0xC0, 0x03]);

        let input = [0x01, 0x02, 0xDB, 0xDD, 0x03, 0xC0];
        let mut state = State::default();
        let mut output = vec![];

        let (consumed, ended) = decode(&input, &mut output, &mut state).unwrap();
        assert!(ended);
        assert_eq!(consumed, 6);
        assert_eq!(&output, &[0x01, 0x02, 0xDB, 0x03]);
    }

    #[test]
    fn decode_partial_escape() {
        let input = [0x01, 0x02, 0xDB];
        let mut state = State::default();
        let mut output = vec![];

        let (consumed, ended) = decode(&input, &mut output, &mut state).unwrap();
        assert!(!ended);
        assert_eq!(consumed, 3);
        assert_eq!(&output, &[0x01, 0x02]);
        assert!(state.in_escape);

        let input = [0xDC, 0x03, 0xC0];
        let (consumed, ended) = decode(&input, &mut output, &mut state).unwrap();
        assert!(ended);
        assert_eq!(consumed, 3);
        assert_eq!(&output, &[0x01, 0x02, 0xC0, 0x03]);
        assert!(!state.in_escape);
    }
}
