use bip32::{ChildNumber, XPrv};
use bip39::{Language, Mnemonic};
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, IsTerminal, Write};
use zeroize::Zeroizing;

type Seeds = Zeroizing<[[u8; 55]; 5]>;

fn recover(phrase: &str) -> Result<Seeds, &'static str> {
    if !matches!(phrase.split_whitespace().count(), 12 | 24) {
        return Err("Expected 12 or 24 English words.");
    }
    let mnemonic = Mnemonic::parse_in_normalized(Language::English, phrase)
        .map_err(|_| "Check the words, their order and the checksum.")?;
    let seed = Zeroizing::new(mnemonic.to_seed_normalized(""));
    drop(mnemonic);
    let derive_error = |_| "Could not derive Snap accounts.";
    let mut branch = XPrv::new(&*seed).map_err(derive_error)?;
    drop(seed);

    // Qubic Snap uses m/44'/83293'/0'/0/index with no BIP39 passphrase.
    for (number, hardened) in [(44, true), (83293, true), (0, true), (0, false)] {
        let child = ChildNumber::new(number, hardened).map_err(derive_error)?;
        branch = branch.derive_child(child).map_err(derive_error)?;
    }
    let mut seeds = Zeroizing::new([[b'z'; 55]; 5]);
    for (index, letters) in seeds.iter_mut().enumerate() {
        let child = ChildNumber::new(index as u32, false).map_err(derive_error)?;
        let mut key = Zeroizing::new(branch.derive_child(child).map_err(derive_error)?.to_bytes());
        // Convert the big-endian key to base 26, leaving the Snap's 'z' padding.
        for letter in letters.iter_mut().rev() {
            if key.iter().all(|byte| *byte == 0) {
                break;
            }
            let mut remainder = 0u16;
            for byte in key.iter_mut() {
                let value = (remainder << 8) | u16::from(*byte);
                *byte = (value / 26) as u8;
                remainder = value % 26;
            }
            *letter = b'a' + remainder as u8;
        }
    }
    Ok(seeds)
}

fn session(out: &mut impl Write) -> io::Result<()> {
    execute!(out, Clear(ClearType::All), MoveTo(0, 0))?;
    write!(
        out,
        "Qubic Snap recovery  |  Accounts 1-5\r\n\r\n\
        Only use a trusted offline computer. This phrase can unlock other assets.\r\n\
        Clipboard history and screen recording can expose your funds.\r\n\r\n\
        Enter 12 or 24 English words, separated by spaces (input hidden).\r\n\
        Press Enter to reveal all five private seeds or Esc to cancel.\r\n"
    )?;
    out.flush()?;
    let mut phrase = Zeroizing::new(String::with_capacity(256));
    loop {
        match event::read()? {
            Event::Paste(text) => phrase.push_str(&Zeroizing::new(text)),
            Event::Key(k) if k.kind != KeyEventKind::Release => match k.code {
                KeyCode::Esc => return Ok(()),
                KeyCode::Enter => break,
                KeyCode::Backspace => {
                    phrase.pop();
                }
                KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => return Ok(()),
                KeyCode::Char(c) => phrase.push(c),
                _ => {}
            },
            _ => {}
        }
    }
    let result = recover(&phrase);
    drop(phrase);
    execute!(out, Clear(ClearType::All), MoveTo(0, 0))?;
    match result {
        Ok(seeds) => {
            write!(
                out,
                "Private Qubic seeds. Keep offline and never share.\r\n\r\n"
            )?;
            for (i, seed) in seeds.iter().enumerate() {
                write!(out, "Account {}  ", i + 1)?;
                out.write_all(seed)?;
                write!(out, "\r\n")?;
            }
            write!(
                out,
                "\r\nCompare each address with your records before using it.\r\n"
            )?;
        }
        Err(message) => write!(out, "{message}\r\n")?,
    }
    write!(out, "\r\nPress Enter or Esc to clear and exit.")?;
    out.flush()?;
    loop {
        if let Event::Key(k) = event::read()?
            && k.kind == KeyEventKind::Press
            && (matches!(k.code, KeyCode::Enter | KeyCode::Esc)
                || (k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL)))
        {
            return Ok(());
        }
    }
}

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    if !io::stdin().is_terminal() || !out.is_terminal() || std::env::args_os().len() != 1 {
        return Err(io::Error::other(
            "Run in a local terminal without arguments or redirection.",
        ));
    }
    terminal::enable_raw_mode()?;
    let result = execute!(out, EnterAlternateScreen).and_then(|_| {
        #[cfg(unix)]
        execute!(out, event::EnableBracketedPaste)?;
        session(&mut out)
    });
    #[cfg(unix)]
    let _ = execute!(out, event::DisableBracketedPaste);
    let close = execute!(out, Clear(ClearType::All), LeaveAlternateScreen);
    let restore = terminal::disable_raw_mode();
    result.and(close).and(restore)
}

#[cfg(test)]
mod tests;
