// RGB Nexus service adapter for OpenSynapse (AGPL-3.0).
using System.Runtime.Versioning;
using System.Security.Principal;
using System.ServiceProcess;

[assembly: SupportedOSPlatform("windows")]
namespace OpenSynapse.ChromaBroker;

internal sealed class Service : ServiceBase
{
    private readonly CancellationTokenSource stop = new();
    private Task? worker;
    internal static string ObjectAcl { get; private set; } = "";

    private static int Main(string[] args)
    {
        if (args is ["--self-test"])
        {
            Configure(WindowsIdentity.GetCurrent().User!.Value, Environment.UserName);
            using var security = EveryoneSecurity.Create();
            using var host = new Service();
            return Program.RunBroker(args, CancellationToken.None);
        }
        if (args.Length != 1) return 2;
        var sid = new SecurityIdentifier(args[0]);
        var account = (NTAccount)sid.Translate(typeof(NTAccount));
        Configure(sid.Value, account.Value.Split('\\').Last());
        Run(new Service { ServiceName = "RgbHubChroma", AutoLog = false, CanShutdown = true });
        return 0;
    }

    private static void Configure(string sid, string name)
    {
        ObjectAcl = $"D:(A;;GA;;;LS)(A;;GA;;;SY)(A;;GA;;;BA)(A;;GA;;;{sid})";
        Environment.SetEnvironmentVariable("USERNAME", name);
        UserSid = sid;
    }

    private static string UserSid = "";

    // A cross-session client can deny both OpenProcess and ProcessIdToSessionId.
    // The local process snapshot includes SessionId without opening a game handle.
    internal static uint? LookupSession(uint pid)
    {
        var processes = System.Diagnostics.Process.GetProcesses();
        try
        {
            foreach (var process in processes)
                if (process.Id == pid && process.SessionId != 0)
                    return (uint)process.SessionId;
            return null;
        }
        finally
        {
            foreach (var process in processes) process.Dispose();
        }
    }

    protected override void OnStart(string[] args)
    {
        worker = Task.Run(() =>
        {
            int result = Program.RunBroker(["--pipe", "RgbHubChromaBroker", "--user", UserSid], stop.Token);
            // Even a clean arbitration loss means we are no longer serving.
            if (!stop.IsCancellationRequested) Environment.Exit(result == 0 ? 1 : result);
        });
    }

    protected override void OnShutdown() => OnStop();
    protected override void OnStop()
    {
        stop.Cancel();
        if (worker?.Wait(TimeSpan.FromSeconds(6)) == false) Environment.Exit(0);
    }
}
