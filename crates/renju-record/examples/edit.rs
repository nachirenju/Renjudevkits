use renju_record::*;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let p = Position::new(
        Board::empty(),
        Stone::Black,
        RuleSpec::Renju,
        PlayContext::FreePlay,
    );
    let mut r = GameRecord::new(RecordId("sample".into()), p);
    let root = r.tree().root();
    let n = r.tree_mut().append(
        root,
        RecordAction::Move(Move {
            at: Coord::parse_label("H8")?,
            stone: Stone::Black,
        }),
    )?;
    r.tree_mut()
        .edit_annotations(n, |a| a.comment = "初手".into())?;
    let sgf = write_sgf(&r)?;
    let imported = read_sgf(std::str::from_utf8(&sgf.bytes)?)?;
    assert_eq!(imported, vec![r]);
    println!("JSON/SGF roundtrip OK; {} SGF bytes", sgf.bytes.len());
    Ok(())
}
