using Xunit;

namespace FolderDlnaServer.Tests;

/// <summary>
/// Pruebas de la capa de interacción 1.2: catálogo y búsqueda del menú de comandos, y la curva
/// breve que usan las cifras animadas. El pintado de la ventana se verifica aparte en la ventana real.
/// </summary>
public sealed class InteraccionTests
{
    [Fact]
    public void CatalogoDeComandosExponeSeccionesYAccionesSegunElEstado()
    {
        var apagado = CommandCatalog.Build(running: false, darkTheme: true);
        var encendido = CommandCatalog.Build(running: true, darkTheme: false);

        Assert.Equal(11, apagado.Count);
        Assert.Equal(apagado.Count, apagado.Select(command => command.Id).Distinct().Count());
        Assert.Equal(apagado.Select(command => command.Id), encendido.Select(command => command.Id));
        Assert.Equal(new[] { "Ir", "Servidor", "Sistema" }, apagado.Select(command => command.Group).Distinct());

        Assert.Equal("Iniciar servidor", apagado.Single(command => command.Id == "server.toggle").Title);
        Assert.Equal("Detener servidor", encendido.Single(command => command.Id == "server.toggle").Title);
        Assert.Equal("Cambiar a tema claro", apagado.Single(command => command.Id == "app.theme").Title);
        Assert.Equal("Cambiar a tema oscuro", encendido.Single(command => command.Id == "app.theme").Title);

        Assert.DoesNotContain(CommandSearch.Filter(encendido, "iniciar"), command => command.Id == "server.toggle");
        Assert.Contains(CommandSearch.Filter(apagado, "iniciar"), command => command.Id == "server.toggle");
        Assert.DoesNotContain(CommandSearch.Filter(apagado, "oscuro"), command => command.Id == "app.theme");
        Assert.Contains(CommandSearch.Filter(encendido, "oscuro"), command => command.Id == "app.theme");
    }

    [Fact]
    public void BusquedaDeComandosIgnoraAcentosYMayusculas()
    {
        var commands = CommandCatalog.Build(running: false, darkTheme: true);

        var direccion = CommandSearch.Filter(commands, "DIRECCION");
        Assert.Equal("server.copy", direccion.Single().Id);

        var configuracion = CommandSearch.Filter(commands, "configuración");
        Assert.Equal("nav.opciones", configuracion.Single().Id);

        var agregar = CommandSearch.Filter(commands, "AGREGAR CARPETA");
        Assert.Equal("folders.add", agregar.Single().Id);
    }

    [Fact]
    public void BusquedaDeComandosPriorizaTitulosSobreCoincidenciasParciales()
    {
        var commands = CommandCatalog.Build(running: false, darkTheme: true);

        var resultados = CommandSearch.Filter(commands, "car");
        Assert.Equal(2, resultados.Count);
        Assert.Equal("nav.carpetas", resultados[0].Id);
        Assert.Equal("folders.add", resultados[1].Id);

        var tema = CommandSearch.Filter(commands, "tema");
        Assert.Equal("app.theme", tema[0].Id);

        var servidor = CommandSearch.Filter(commands, "servidor");
        Assert.Equal("server.toggle", servidor[0].Id);
    }

    [Fact]
    public void BusquedaVaciaConservaElCatalogoYSinCoincidenciasDevuelveListaVacia()
    {
        var commands = CommandCatalog.Build(running: false, darkTheme: true);

        Assert.Equal(commands.Select(command => command.Id), CommandSearch.Filter(commands, null).Select(command => command.Id));
        Assert.Equal(commands.Select(command => command.Id), CommandSearch.Filter(commands, "   ").Select(command => command.Id));
        Assert.Empty(CommandSearch.Filter(commands, "zzzz"));
        Assert.Empty(CommandSearch.Filter(commands, "iniciar zzzz"));
    }

    [Fact]
    public void NormalizacionDeBusquedaQuitaAcentosYColapsaEspacios()
    {
        Assert.Equal("direccion con acentos", CommandSearch.Normalize("  Dirección\tCON   acentos "));
        Assert.Equal("informacion", CommandSearch.Normalize("Información"));
        Assert.Equal(string.Empty, CommandSearch.Normalize(null));
        Assert.Equal(string.Empty, CommandSearch.Normalize("   "));
    }

    [Fact]
    public void CurvaDeSalidaEsMonotonaYRespetaLosExtremos()
    {
        Assert.Equal(0d, Ui.EaseOutCubic(0d));
        Assert.Equal(1d, Ui.EaseOutCubic(1d));
        Assert.Equal(0.875d, Ui.EaseOutCubic(0.5d), precision: 10);
        Assert.Equal(0d, Ui.EaseOutCubic(-1d));
        Assert.Equal(1d, Ui.EaseOutCubic(2d));

        var anterior = 0d;
        for (var step = 1; step <= 20; step++)
        {
            var actual = Ui.EaseOutCubic(step / 20d);
            Assert.True(actual >= anterior);
            Assert.InRange(actual, 0d, 1d);
            anterior = actual;
        }
    }
}
