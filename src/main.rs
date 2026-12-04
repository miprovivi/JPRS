use plotters::prelude::*;
mod values;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    
    let mol = "Methylphenidate";
    
    let mols = values::journal_get_mol_list("journal.json");
    let times = values::journal_get_start_end("journal.json");

    println!("{:?}", mols);
    println!("{:?}", times);

    let root = BitMapBackend::new("plotters-doc-data/0.png", (1280, 960)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root)
        .caption("everything", ("sans-serif", 50).into_font())
        .margin(5)
        .x_label_area_size(30)
        .y_label_area_size(30)
        .build_cartesian_2d( times[0]..times[1]+100000,0f32..200f32)?;

    chart.configure_mesh().draw()?;

   for m in mols{
    let values = values::journal_read_one_mol("journal.json",&m);
    for i in 0..values.0.len() {
        chart.draw_series(std::iter::once(Circle::new((values.0[i], values.1[i] as f32), 2, BLUE.filled())))?
            .label("point (0.5, 0.25)")
            .legend(|(x, y)| Circle::new((x + 10, y), 5, BLUE.filled()));

    }
   }
    
    


    root.present()?;

    Ok(())
}