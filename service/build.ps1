$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $sdk = (Resolve-Path '.\.tools').Path
    $env:DOTNET_CLI_HOME = "$PSScriptRoot\obj"
    New-Item -ItemType Directory -Force obj\broker,out | Out-Null
    $revision = '055f4f0531cbfbb4c1c9cacd45c20d3e8444db07'
    $sources = @{
        'LICENSE' = '8486a10c4393cee1c25392769ddd3b2d6c242d6ec7928e1414efff7dfb2f07ef'
        'src/OpenSynapse.ChromaBroker/ChromaAppPipeHost.cs' = 'ef39a15a9e87d3e4f970a1487845930c305a2885de8e02a758ac2dec70132c9e'
        'src/OpenSynapse.ChromaBroker/ChromaBrokerPipeClient.cs' = 'f0893c6a83f10a00f8eb3b53b3128f6b48f1405ae3e649e846f5f3a95b0d4921'
        'src/OpenSynapse.ChromaBroker/ChromaFrameDecoder.cs' = '16b7ea9ceca72dab3464b7c25173629eb9e6a74a74b33dc06241e5523bd73447'
        'src/OpenSynapse.ChromaBroker/ChromaNativeInterop.cs' = 'b7374f74742bef7c64a51817a75ae91a764395bd18376752319ecb427ae6c9ae'
        'src/OpenSynapse.ChromaBroker/ChromaObjectCatalog.cs' = '5be2d52b5bddf65869fd233ad852f3cf09840a8e72518a6350a1e4a318b08eec'
        'src/OpenSynapse.ChromaBroker/ChromaSharedMemoryServer.cs' = '5db9269e1e2efe85769b5323fbfb20c225e2d477753b917113d3e8b3c2b4c0df'
        'src/OpenSynapse.ChromaBroker/keystream.bin' = 'b62241c693107383e5d70919070adcc7df66523105c229c3c6f745dceaca244d'
        'src/OpenSynapse.ChromaBroker/Program.cs' = '5b8c8069fc366c86e2b7ecba67852a3392e0eadc360120dc7b95162e7cf783b8'
        'src/OpenSynapse.ChromaSdk.Protocol/ChromaSdkProtocol.cs' = '97586e7f587661498dec8ef291759f3e8c2b965158312802f4be9ffea950d8ff'
    }
    # Cache only verified files; never compile arbitrary files from the dependency directory.
    $cache = Join-Path $PSScriptRoot "obj/upstream/$revision"
    New-Item -ItemType Directory -Force $cache | Out-Null
    foreach ($entry in $sources.GetEnumerator()) {
        $leaf = Split-Path $entry.Key -Leaf
        $file = Join-Path $cache $leaf
        if (!(Test-Path -LiteralPath $file -PathType Leaf) -or (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $entry.Value) {
            $url = "https://raw.githubusercontent.com/A1mAssist/OpenSynapse/$revision/$($entry.Key)"
            Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $file -TimeoutSec 60
            if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $entry.Value) {
                throw "OpenSynapse digest mismatch: $leaf"
            }
        }
        if ($leaf -ne 'LICENSE') { Copy-Item -LiteralPath $file -Destination obj/broker -Force }
    }
    function Update-BrokerSource($file, $before, $after) {
        $path = "$PSScriptRoot\obj\broker\$file.cs"
        $source = [IO.File]::ReadAllText($path)
        if (!$source.Contains($before)) { throw "Unexpected upstream source: $file" }
        [IO.File]::WriteAllText($path, $source.Replace($before, $after))
    }
    Update-BrokerSource Program 'private static int Main(string[] args)' 'internal static int RunBroker(string[] args, CancellationToken token)'
    Update-BrokerSource Program 'using var stop = new CancellationTokenSource();' 'using var stop = CancellationTokenSource.CreateLinkedTokenSource(token);'
    Update-BrokerSource Program 'EnsureChromaAppsEnabled();' '// Registry setup belongs to the installer, not LocalService.'
    Update-BrokerSource Program 'SpecialFolder.CommonApplicationData' 'SpecialFolder.LocalApplicationData'
    Update-BrokerSource Program '"OpenSynapse",' '"RgbHub",'
    Update-BrokerSource ChromaBrokerPipeClient 'PipeDirection.Out, PipeOptions.None)' 'PipeDirection.Out, PipeOptions.None, System.Security.Principal.TokenImpersonationLevel.Anonymous)'
    Update-BrokerSource ChromaBrokerPipeClient 'if (!_unavailableLogged)' 'if (!_unavailableLogged || exception is UnauthorizedAccessException && Environment.TickCount64 % 10000 < 1010)'
    Update-BrokerSource ChromaBrokerPipeClient 'unavailable; retrying every second.' 'unavailable ({exception.Message}, {exception.HResult}); retrying every second.'
    Update-BrokerSource ChromaNativeInterop 'private const string Sddl = "D:(A;;GA;;;WD)";' 'private static string Sddl => Service.ObjectAcl;'
    # LocalService cannot open arbitrary game processes. Query the PID's session on access denied.
    Update-BrokerSource ChromaSharedMemoryServer 'var handle = OpenProcess(ProcessQueryLimitedInformation, false, pid);' @'
        var handle = OpenProcess(ProcessQueryLimitedInformation, false, pid);
        if (handle == IntPtr.Zero && Marshal.GetLastPInvokeError() == 5)
            return Service.LookupSession(pid).HasValue;
'@
    Update-BrokerSource ChromaSharedMemoryServer 'return ProcessIdToSessionId(pid, out var sessionId) ? sessionId : 1;' 'return ProcessIdToSessionId(pid, out var sessionId) ? sessionId : Service.LookupSession(pid) ?? 1;'
    & "$sdk\dotnet.exe" build RgbHubChroma.csproj -c Release -p:NuGetAudit=false
    if ($LASTEXITCODE) { throw 'Build failed' }
    Copy-Item bin\Release\net10.0\*.dll,bin\Release\net10.0\*.json,"$sdk\dotnet.exe","$sdk\LICENSE.txt","$sdk\ThirdPartyNotices.txt" out
    Copy-Item "$cache\LICENSE" out\OpenSynapse-LICENSE.txt
    foreach ($dir in 'host\fxr','shared\Microsoft.NETCore.App') {
        New-Item -ItemType Directory -Force "out\$dir" | Out-Null
        $runtime = Get-ChildItem "$sdk\$dir" -Directory -Filter '10.0.*' | Sort-Object {[version]$_.Name} -Descending | Select-Object -First 1
        Copy-Item -LiteralPath $runtime.FullName -Destination "out\$dir" -Recurse -Force
    }
    & .\out\dotnet.exe .\out\RgbHubChroma.dll --self-test
    if ($LASTEXITCODE) { throw 'Service self-test failed' }
} finally { Pop-Location }
