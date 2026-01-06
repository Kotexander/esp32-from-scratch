use super::{END, ESC, ESC_END, ESC_ESC};

pub fn encode(input: &[u8], output: &mut Vec<u8>) {
    let mut offset = 0;
    for (i, &byte) in input.iter().enumerate() {
        match byte {
            END => {
                output.extend_from_slice(&input[offset..i]);
                output.extend_from_slice(&[ESC, ESC_END]);
                offset = i + 1;
            }
            ESC => {
                output.extend_from_slice(&input[offset..i]);
                output.extend_from_slice(&[ESC, ESC_ESC]);
                offset = i + 1;
            }
            _ => {}
        }
    }

    output.extend_from_slice(&input[offset..]);
}
// pub fn encode_write(input: &[u8], mut output: impl Write) -> std::io::Result<()> {
//     let mut offset = 0;
//     for (i, &byte) in input.iter().enumerate() {
//         match byte {
//             END => {
//                 output.write_all(&input[offset..i])?;
//                 output.write_all(&[ESC, ESC_END])?;
//                 offset = i + 1;
//             }
//             ESC => {
//                 output.write_all(&input[offset..i])?;
//                 output.write_all(&[ESC, ESC_ESC])?;
//                 offset = i + 1;
//             }
//             _ => {}
//         }
//     }

//     output.write_all(&input[offset..])
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_simple() {
        let input = [0x01, 0x02, 0x03];
        let mut output = Vec::new();
        encode(&input, &mut output);
        assert_eq!(output, [0x01, 0x02, 0x03]);
    }

    #[test]
    fn encode_end() {
        let input = [0x01, 0x02, 0xC0, 0x03];
        let mut output = Vec::new();
        encode(&input, &mut output);
        assert_eq!(output, [0x01, 0x02, 0xDB, 0xDC, 0x03]);

        let input = [0x01, 0x02, 0xC0];
        let mut output = Vec::new();
        encode(&input, &mut output);
        assert_eq!(output, [0x01, 0x02, 0xDB, 0xDC]);

        let input = [0x01, 0x02, 0xC0, 0xC0, 0x03];
        let mut output = Vec::new();
        encode(&input, &mut output);
        assert_eq!(output, [0x01, 0x02, 0xDB, 0xDC, 0xDB, 0xDC, 0x03]);
    }

    #[test]
    fn encode_esc() {
        let input = [0x01, 0x02, 0xDB, 0x03];
        let mut output = Vec::new();
        encode(&input, &mut output);
        assert_eq!(output, [0x01, 0x02, 0xDB, 0xDD, 0x03]);

        let input = [0x01, 0x02, 0xDB];
        let mut output = Vec::new();
        encode(&input, &mut output);
        assert_eq!(output, [0x01, 0x02, 0xDB, 0xDD]);

        let input = [0x01, 0x02, 0xDB, 0xDB, 0x03];
        let mut output = Vec::new();
        encode(&input, &mut output);
        assert_eq!(output, [0x01, 0x02, 0xDB, 0xDD, 0xDB, 0xDD, 0x03]);
    }
}
