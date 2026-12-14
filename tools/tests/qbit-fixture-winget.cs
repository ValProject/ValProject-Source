using System;using System.IO;using System.Threading;
public static class WingetFixture {
 public static void Main(string[] args){
  File.AppendAllText(Environment.GetEnvironmentVariable("VALPROJECT_QBIT_TEST_ARGLOG"),String.Join(" ",args)+"\n");
  Thread.Sleep(1000);
  if(Environment.GetEnvironmentVariable("VALPROJECT_QBIT_TEST_MODE")=="fail")Environment.Exit(7);
  var client=Environment.GetEnvironmentVariable("VALPROJECT_QBIT_TEST_CLIENT");
  Directory.CreateDirectory(Path.GetDirectoryName(client));File.WriteAllText(client,"fixture; never executed");
  Console.WriteLine("Synthetic installation complete");
 }
}
