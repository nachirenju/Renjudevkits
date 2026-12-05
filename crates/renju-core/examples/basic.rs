use renju_core::*;
fn main() -> Result<(), Error> {
    let p = Position::new(
        Board::empty(),
        Stone::Black,
        RuleSpec::Renju,
        PlayContext::FreePlay,
    );
    let mut g = Game::from_position(p)?;
    g.play(Coord::parse_label("H8")?)?;
    assert_eq!(g.play(Coord::parse_label("H8")?), Err(Error::Occupied));
    println!("{:?}", canonicalize(g.position()).key);
    Ok(())
}
