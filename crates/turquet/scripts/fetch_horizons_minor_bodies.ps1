# Fetches the JPL Horizons inputs of `fit_minor_bodies.py`: heliocentric ICRF
# state vectors at 32-day steps, and apparent geocentric ecliptic positions
# (quantities 20 and 31) at 149-day steps for the comparison cohort. Each body
# lands in its own new directory under -OutDirectory; downloaded text is data
# and is only ever read by the fitting script.
param(
    [Parameter(Mandatory = $true)]
    [string]$OutDirectory
)

$ErrorActionPreference = 'Stop'

$bodies = @(
    [PSCustomObject]@{ Name = 'chiron'; Command = '2060;' },
    [PSCustomObject]@{ Name = 'ceres'; Command = '1;' },
    [PSCustomObject]@{ Name = 'pallas'; Command = '2;' },
    [PSCustomObject]@{ Name = 'juno'; Command = '3;' },
    [PSCustomObject]@{ Name = 'vesta'; Command = '4;' }
)

$vectors = [ordered]@{
    format = 'text'
    OBJ_DATA = "'YES'"
    MAKE_EPHEM = "'YES'"
    EPHEM_TYPE = "'VECTORS'"
    CENTER = "'500@10'"
    REF_PLANE = "'FRAME'"
    REF_SYSTEM = "'ICRF'"
    VEC_TABLE = "'2'"
    VEC_CORR = "'NONE'"
    OUT_UNITS = "'AU-D'"
    CSV_FORMAT = "'YES'"
    VEC_LABELS = "'NO'"
    START_TIME = "'1884-01-01'"
    STOP_TIME = "'2101-01-01'"
    STEP_SIZE = "'32 d'"
}
$observer = [ordered]@{
    format = 'text'
    OBJ_DATA = "'NO'"
    MAKE_EPHEM = "'YES'"
    EPHEM_TYPE = "'OBSERVER'"
    CENTER = "'500@399'"
    QUANTITIES = "'20,31'"
    ANG_FORMAT = "'DEG'"
    EXTRA_PREC = "'YES'"
    CSV_FORMAT = "'YES'"
    TIME_TYPE = "'TT'"
    START_TIME = "'1885-01-01'"
    STOP_TIME = "'2099-12-31'"
    STEP_SIZE = "'149 d'"
}

function Get-Horizons($parameters, $command, $path) {
    $all = [ordered]@{ COMMAND = "'$command'" }
    foreach ($entry in $parameters.GetEnumerator()) { $all[$entry.Key] = $entry.Value }
    $query = ($all.GetEnumerator() | ForEach-Object {
        '{0}={1}' -f [Uri]::EscapeDataString($_.Key), [Uri]::EscapeDataString($_.Value)
    }) -join '&'
    Invoke-WebRequest -Uri "https://ssd.jpl.nasa.gov/api/horizons.api?$query" -OutFile $path
}

foreach ($body in $bodies) {
    foreach ($kind in @('vectors', 'observer')) {
        $directory = Join-Path $OutDirectory "$kind-$($body.Name)"
        New-Item -ItemType Directory -Path $directory | Out-Null
        $parameters = if ($kind -eq 'vectors') { $vectors } else { $observer }
        Get-Horizons $parameters $body.Command (Join-Path $directory 'horizons.txt')
        Start-Sleep -Seconds 2
    }
}
