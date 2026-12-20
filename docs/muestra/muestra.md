# Documento de muestra

Texto con **negrita**, *cursiva*, ***ambas***, ~~tachado~~, `código` y un
[enlace](https://example.com). Esta línea sigue en el mismo párrafo.  
Esta empieza tras un salto.

## Listas

- Uno
  - Dos
    - Tres
- Cuatro

3. Empieza en tres
4. Cuatro

- [x] Tarea hecha
- [ ] Tarea pendiente

## Cita

> Una cita con **énfasis**.
>
> > Y otra dentro.

## Código

```rust
fn main() {
    println!("<hola> & adiós");

    let larga = "una línea muy larga que no cabe en el ancho de la ventana y por eso tiene que partirse en dos";
}
```

```bash
# Comentario
sudo nft -f /etc/nftables.conf && echo "Listo: $USER" | tee -a registro.txt
```

```yaml
servicio:
  puerto: 8080
  activo: true
  nombre: "tirion"
```

```
Sin lenguaje, sin color
```

## Tabla

| Izquierda | Centro | Derecha |
|-----------|:------:|--------:|
| ñandú     | `a`    |      10 |
| **b**     | 日本   |    2000 |

---

### Imágenes

![Imagen local](imagen.png)

![Imagen que no existe](falta.png)

![Imagen remota](https://example.com/a.png)

#### HTML incrustado

<p align="center">
  <img src="imagen.png" alt="" width="160"><br>
  Centrado, con <b>negrita</b>, H<sub>2</sub>O y <kbd>Ctrl</kbd>
</p>

<iframe src="x">Una etiqueta no admitida se muestra como texto</iframe>
