use super::recover;

// Public BIP39 test vectors. Expected outputs from @metamask/key-tree 7.0.0
// and the Qubic Snap's hexToBase26 conversion.

#[test]
fn snap_12_words() {
    let phrase = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let expected = [
        *b"bfgbxgveounyfdeguzpdbobmyrgyhnkcgkxoevborijidnndrdmgtik",
        *b"dosulmagmjawhgozijupedlwymnjlbprrphtikkfzelwidqpiyeumfu",
        *b"cmaypmxbenkcymbrlvnphegetruezylxuqoflgzdgluyicavfdqjeku",
        *b"eeutiyquqakhjuwwpcjckppurewivgkcdhilgvqpcnaluwdiwommvuu",
        *b"bmowyjwnzjtexmopxkzpflsntiphxeqeodrucayqdwyzgsuyjfhnetc",
    ];
    assert_eq!(*recover(phrase).unwrap(), expected);
    assert_eq!(*recover(&phrase.replace(' ', "  ")).unwrap(), expected);
}

#[test]
fn snap_24_words() {
    let phrase = "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo vote";
    let expected = [
        *b"zravkhmvoxzabwlahkhllgavqspraiaiyhqffeqnnnbfuwtnhfugvzt",
        *b"bttxlcsgoxdeozllfpxfdtmammgxufvbnzkvshymimgnkfvrhqzgtta",
        *b"zwsguimbistwmoxfhpzfeulrgcldobknsfzbvvdbpuefycpplsrkdam",
        *b"zdseotgptlgivvxwfllxwdsqoiubvlovxytbbxoquqvqyjdnxiefomc",
        *b"dlyutyjaqxqqpvvmsftwbrbozkdfgxuxybyzmtwsunljgcxxzcqvexp",
    ];
    assert_eq!(*recover(phrase).unwrap(), expected);
    assert_eq!(*recover(&phrase.replace(' ', "  ")).unwrap(), expected);
}

#[test]
fn rejects_invalid_length_words_and_checksum() {
    for phrase in [
        "abandon ".repeat(11),
        "abandon ".repeat(12),
        "xyz ".repeat(24),
        "abandon ".repeat(14) + "address",
    ] {
        assert!(recover(&phrase).is_err());
    }
}
