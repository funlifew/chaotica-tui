//! Generate README equations and gallery entries from the simulation catalog.

use chaotica_tui::physics::attractor::Attractor;

fn main() {
    for system in Attractor::ALL {
        let spec = system.spec();
        let slug = spec.slug;
        let name = spec.name;

        println!("### {name}\n");
        println!("{}\n", spec.description);
        println!("| Phase-space snapshot | Orbit preview (click for MP4) |");
        println!("| :---: | :---: |");
        println!(
            "| [![{name} dashboard](docs/media/{slug}.png)](docs/media/{slug}.png) | [![{name} animated orbit](docs/media/{slug}.gif)](docs/media/{slug}.mp4) |\n"
        );
        println!("[Watch MP4](docs/media/{slug}.mp4) · [Full screenshot](docs/media/{slug}.png)\n");

        println!("$$");
        println!(r"\begin{{aligned}}");
        for (index, (axis, equation)) in ["x", "y", "z"].into_iter().zip(spec.latex).enumerate() {
            println!(
                r"\dot{{{axis}}}&={equation}{}",
                if index < 2 { r"\\" } else { "" }
            );
        }
        println!(r"\end{{aligned}}");
        println!("$$\n");

        let defaults = spec
            .parameters
            .iter()
            .map(|parameter| {
                let value = if parameter.default == 8.0 / 3.0 && parameter.latex == r"\beta" {
                    r"\frac{8}{3}".into()
                } else {
                    parameter.default.to_string()
                };
                format!("{}={value}", parameter.latex)
            })
            .collect::<Vec<_>>()
            .join(r",\quad ");
        println!("**Default parameters:** ${defaults}$\n");
        println!(
            "**Initial condition:** $(x_0,y_0,z_0)=({},{},{})$ · **Step:** $h={}$\n",
            spec.initial.x, spec.initial.y, spec.initial.z, spec.dt,
        );
        println!("Launch: `chaotica-tui --system {slug}`\n");
    }
}
