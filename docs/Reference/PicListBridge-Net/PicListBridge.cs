using System;
using System.Diagnostics.CodeAnalysis;
using System.IO;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Text.Json;

namespace PicListBridge
{
    class Program
    {
        private const string DefaultApiPort = "36677";
        private const string DefaultApiHost = "127.0.0.1";

        static int Main(string[] args)
        {
            if (args.Length < 1)
            {
                Console.Error.WriteLine("Usage: PicListBridge.exe <image_path>");
                return 1;
            }

            string imagePath = args[0];
            imagePath = Environment.ExpandEnvironmentVariables(imagePath);
            imagePath = Path.GetFullPath(imagePath);

            try
            {
                string url = UploadImage(imagePath);
                Console.WriteLine(url);
                return 0;
            }
            catch (Exception ex)
            {
                Console.Error.WriteLine($"Error: {ex.Message}");
                return 1;
            }
        }

        [UnconditionalSuppressMessage("AOT", "IL3050:Calling members on 'System.Type' can break functionality when trimming",
            Justification = "JsonDocument is used with simple JSON parsing, no complex type reflection needed")]
        [UnconditionalSuppressMessage("Trimming", "IL2026:Using member 'System.Text.Json.JsonSerializer' which has 'RequiresUnreferencedCodeAttribute'",
            Justification = "JsonDocument.Parse is trim-safe for simple JSON structures")]
        static string UploadImage(string imagePath)
        {
            if (!File.Exists(imagePath))
                throw new FileNotFoundException($"Image file not found: {imagePath}");

            string apiHost = Environment.GetEnvironmentVariable("PICLIST_API_HOST") ?? DefaultApiHost;
            string apiPort = Environment.GetEnvironmentVariable("PICLIST_API_PORT") ?? DefaultApiPort;
            string apiKey = Environment.GetEnvironmentVariable("PICLIST_API_KEY");

            string apiUrl = $"http://{apiHost}:{apiPort}/upload";
            if (!string.IsNullOrEmpty(apiKey))
                apiUrl += $"?key={Uri.EscapeDataString(apiKey)}";

            string fileName = Path.GetFileName(imagePath);
            string contentType = GetContentType(fileName);
            byte[] imageData = File.ReadAllBytes(imagePath);

            // Use MultipartFormDataContent (handles boundary automatically)
            using var client = new HttpClient();
            client.Timeout = TimeSpan.FromSeconds(120);

            using var content = new MultipartFormDataContent();
            var imageContent = new ByteArrayContent(imageData);
            imageContent.Headers.ContentType = new MediaTypeHeaderValue(contentType);
            content.Add(imageContent, "file", fileName);

            var request = new HttpRequestMessage(HttpMethod.Post, apiUrl);
            request.Content = content;

            using var response = client.Send(request, HttpCompletionOption.ResponseContentRead);
            response.EnsureSuccessStatusCode();

            string responseBody = response.Content.ReadAsStringAsync().GetAwaiter().GetResult();
            return ParseResponse(responseBody);
        }

        static string GetContentType(string fileName)
        {
            string ext = Path.GetExtension(fileName).ToLowerInvariant();
            return ext switch
            {
                ".jpg" or ".jpeg" => "image/jpeg",
                ".png" => "image/png",
                ".gif" => "image/gif",
                ".webp" => "image/webp",
                ".bmp" => "image/bmp",
                ".svg" => "image/svg+xml",
                _ => "application/octet-stream"
            };
        }

        [UnconditionalSuppressMessage("AOT", "IL3050:Calling members on 'System.Type' can break functionality when trimming",
            Justification = "JsonDocument is used with simple JSON parsing, no complex type reflection needed")]
        [UnconditionalSuppressMessage("Trimming", "IL2026:Using member 'System.Text.Json.JsonSerializer' which has 'RequiresUnreferencedCodeAttribute'",
            Justification = "JsonDocument.Parse is trim-safe for simple JSON structures")]
        static string ParseResponse(string responseBody)
        {
            using JsonDocument doc = JsonDocument.Parse(responseBody);
            JsonElement root = doc.RootElement;

            if (root.TryGetProperty("success", out JsonElement successEl) && !successEl.GetBoolean())
            {
                string msg = root.TryGetProperty("message", out JsonElement msgEl) ? msgEl.GetString() : "Unknown error";
                throw new Exception($"Upload failed: {msg}");
            }

            if (root.TryGetProperty("result", out JsonElement resultEl))
            {
                if (resultEl.ValueKind == JsonValueKind.Array && resultEl.GetArrayLength() > 0)
                    return resultEl[0].GetString()!;
            }

            throw new Exception("Upload succeeded but no URL in response");
        }
    }
}
