//! Prueba de integración real de la miniatura con Windows Shell + GDI.
//!
//! Depende del Shell y de los códecs de miniaturas de Windows, por eso está
//! ignorada por defecto. Se ejecuta a mano desde `rust/`:
//! `.\scripts\cargo.ps1 test -p vibedlna-core --test shell_thumbnail '--' --ignored --nocapture`

#![cfg(windows)]

use image::RgbImage;
use std::fs;
use tempfile::tempdir;
use vibedlna_core::thumbnail::ThumbnailProvider;
use vibedlna_core::windows_thumbnail::WindowsThumbnailProvider;

const ANCHO_BMP: u32 = 80;
const ALTO_BMP: u32 = 60;

#[test]
#[ignore = "depende del Shell y de los códecs de miniaturas de Windows; ejecutar con --ignored"]
fn genera_jpeg_320x180_de_un_bmp_real_y_rechaza_un_inexistente() {
    let dir = tempdir().expect("crear carpeta temporal");
    let bmp = dir.path().join("patron.bmp");
    let salida = dir.path().join("miniatura.jpg");
    fs::write(&bmp, bmp_24_bits(ANCHO_BMP, ALTO_BMP)).expect("escribir el BMP");
    eprintln!(
        "BMP de prueba: {} ({} bytes, {}×{})",
        bmp.display(),
        fs::metadata(&bmp).expect("metadatos del BMP").len(),
        ANCHO_BMP,
        ALTO_BMP
    );

    let proveedor = WindowsThumbnailProvider;
    let generada = proveedor.try_save(&bmp, &salida);
    assert!(
        generada,
        "el Shell debería generar una miniatura real del BMP"
    );
    assert!(salida.is_file(), "el JPG de salida debe existir");

    let bytes = fs::read(&salida).expect("leer el JPG");
    assert!(!bytes.is_empty(), "el JPG no debe estar vacío");
    assert!(
        bytes.starts_with(&[0xFF, 0xD8]),
        "el archivo debe empezar con la marca SOI de JPEG"
    );
    assert!(
        bytes.ends_with(&[0xFF, 0xD9]),
        "el archivo debe terminar con la marca EOI de JPEG"
    );

    let formato = image::guess_format(&bytes).expect("reconocer el formato del JPG");
    assert_eq!(formato, image::ImageFormat::Jpeg);
    let imagen = image::load_from_memory(&bytes).expect("decodificar el JPG");
    assert_eq!(
        (imagen.width(), imagen.height()),
        (320, 180),
        "la miniatura debe medir 320×180"
    );
    eprintln!(
        "JPG generado: {} bytes, {}×{}, formato {:?}",
        bytes.len(),
        imagen.width(),
        imagen.height(),
        formato
    );

    // El patrón es de cuatro cuadrantes: rojo y verde arriba, azul y amarillo
    // abajo. Comprobar el color medio de cada cuadrante verifica de paso el
    // orden BGRA, la orientación top-down, el recorte 4:3→16:9 y que el JPG
    // tiene contenido real (no está en blanco ni en negro).
    let rgb = imagen.to_rgb8();
    for (nombre, (x0, y0, x1, y1), esperado) in [
        (
            "rojo (arriba izquierda)",
            (30, 20, 110, 65),
            [220.0, 30.0, 30.0],
        ),
        (
            "verde (arriba derecha)",
            (210, 20, 290, 65),
            [30.0, 190.0, 50.0],
        ),
        (
            "azul (abajo izquierda)",
            (30, 115, 110, 160),
            [30.0, 60.0, 220.0],
        ),
        (
            "amarillo (abajo derecha)",
            (210, 115, 290, 160),
            [230.0, 200.0, 30.0],
        ),
    ] {
        let medio = color_medio(&rgb, x0, y0, x1, y1);
        eprintln!(
            "  {nombre}: medio = ({:.1}, {:.1}, {:.1}), esperado ~({:.0}, {:.0}, {:.0})",
            medio[0], medio[1], medio[2], esperado[0], esperado[1], esperado[2]
        );
        for canal in 0..3 {
            assert!(
                (medio[canal] - esperado[canal]).abs() <= 50.0,
                "{nombre}: canal {canal} = {:.1}, se esperaba ~{:.1}",
                medio[canal],
                esperado[canal]
            );
        }
    }

    // Un archivo inexistente debe fallar limpiamente y no dejar el JPG.
    let ausente = dir.path().join("no-existe.bmp");
    let salida_ausente = dir.path().join("no-existe.jpg");
    assert!(
        !proveedor.try_save(&ausente, &salida_ausente),
        "un BMP inexistente no debe generar miniatura"
    );
    assert!(
        !salida_ausente.exists(),
        "no debe quedar un JPG para un archivo inexistente"
    );
    eprintln!("Archivo inexistente: try_save devolvió false y no creó el JPG, correcto.");

    // Si la escritura no puede completarse (carpeta destino inexistente), el
    // proveedor debe devolver false sin pánico y sin dejar nada a medias.
    let sin_carpeta = dir.path().join("carpeta-que-no-existe");
    let salida_sin_carpeta = sin_carpeta.join("miniatura.jpg");
    assert!(
        !proveedor.try_save(&bmp, &salida_sin_carpeta),
        "una escritura imposible debe devolver false"
    );
    assert!(
        !salida_sin_carpeta.exists() && !sin_carpeta.exists(),
        "no debe quedar nada tras fallar la escritura"
    );
    eprintln!("Escritura imposible: try_save devolvió false y no creó nada, correcto.");
}

/// Color medio RGB de una región del JPG ya decodificado.
fn color_medio(imagen: &RgbImage, x0: u32, y0: u32, x1: u32, y1: u32) -> [f64; 3] {
    let mut suma = [0.0f64; 3];
    let mut n = 0usize;
    for y in y0..y1 {
        for x in x0..x1 {
            let pixel = imagen.get_pixel(x, y);
            for (canal, total) in suma.iter_mut().enumerate() {
                *total += pixel[canal] as f64;
            }
            n += 1;
        }
    }
    [suma[0] / n as f64, suma[1] / n as f64, suma[2] / n as f64]
}

/// Construye un BMP 24 bits real (BITMAPFILEHEADER + BITMAPINFOHEADER + filas
/// BGR alineadas a 4 bytes, de abajo arriba). No usa ninguna librería de imagen:
/// los bytes se escriben a mano para que la prueba no dependa de un codificador.
fn bmp_24_bits(ancho: u32, alto: u32) -> Vec<u8> {
    assert!(
        ancho > 0 && alto > 0,
        "el BMP debe tener dimensiones positivas"
    );
    let fila_datos = ancho * 3;
    let fila_alineada = (fila_datos + 3) & !3;
    let pixeles = fila_alineada as usize * alto as usize;
    let tamano_archivo = 54 + pixeles;

    let mut bmp = Vec::with_capacity(tamano_archivo);
    // BITMAPFILEHEADER (14 bytes).
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&(tamano_archivo as u32).to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&54u32.to_le_bytes());
    // BITMAPINFOHEADER (40 bytes).
    bmp.extend_from_slice(&40u32.to_le_bytes());
    bmp.extend_from_slice(&(ancho as i32).to_le_bytes());
    bmp.extend_from_slice(&(alto as i32).to_le_bytes()); // positivo: filas de abajo arriba
    bmp.extend_from_slice(&1u16.to_le_bytes()); // planos
    bmp.extend_from_slice(&24u16.to_le_bytes()); // bits por píxel
    bmp.extend_from_slice(&0u32.to_le_bytes()); // compresión BI_RGB
    bmp.extend_from_slice(&(pixeles as u32).to_le_bytes());
    bmp.extend_from_slice(&2835i32.to_le_bytes()); // 72 ppp
    bmp.extend_from_slice(&2835i32.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());

    // Filas BGR de la inferior a la superior, con relleno hasta múltiplo de 4.
    for y in (0..alto).rev() {
        for x in 0..ancho {
            let [r, g, b] = color_de_patron(x, y, ancho, alto);
            bmp.extend_from_slice(&[b, g, r]);
        }
        let relleno = (fila_alineada - fila_datos) as usize;
        bmp.resize(bmp.len() + relleno, 0);
    }
    assert_eq!(bmp.len(), tamano_archivo, "tamaño del BMP coherente");
    bmp
}

/// Cuatro cuadrantes sólidos; `y = 0` es la fila superior.
fn color_de_patron(x: u32, y: u32, ancho: u32, alto: u32) -> [u8; 3] {
    let izquierda = x < ancho / 2;
    let arriba = y < alto / 2;
    match (izquierda, arriba) {
        (true, true) => [220, 30, 30],    // rojo
        (false, true) => [30, 190, 50],   // verde
        (true, false) => [30, 60, 220],   // azul
        (false, false) => [230, 200, 30], // amarillo
    }
}
