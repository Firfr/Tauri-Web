// 防止在 Windows 发布版本中出现额外的控制台窗口，不要删除此行！
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// 导入 serde_json 的 Value 类型，用于解析 JSON 配置文件
use serde_json::Value;
// 导入环境变量操作模块
use std::env;
// 导入文件系统操作模块
use std::fs;
// 导入标准库中的路径处理模块
use std::path::Path;
// 导入 Tauri 的核心组件：WebviewUrl 和 WebviewWindowBuilder
use tauri::{WebviewUrl, WebviewWindowBuilder};

// 程序主函数入口
fn main() {
  #[cfg(debug_assertions)]
  println!("[调试] === 程序启动 ===");

  #[cfg(debug_assertions)]
  println!("[调试] 获取可执行文件路径");
  let exe_dir = match env::current_exe() {
    Ok(exe_path) => {
      #[cfg(debug_assertions)]
      println!("[调试] 获取到 exe 路径：{:?}", exe_path);

      match exe_path.parent() {
        Some(dir) => {
          #[cfg(debug_assertions)]
          println!("[调试] 获取到 exe 目录：{:?}", dir);
          dir.to_path_buf()
        }
        None => {
          #[cfg(debug_assertions)]
          eprintln!("[调试] ❌ 无法获取 exe 父目录");
          return;
        }
      }
    }
    Err(_e) => {
      #[cfg(debug_assertions)]
      eprintln!("[调试] ❌ 无法获取当前 exe 路径：{:?}", _e);
      return;
    }
  };

  // 拼接数据目录路径
  let data_dir = exe_dir.join("数据");

  #[cfg(debug_assertions)]
  println!("[调试] 开始初始化 Tauri 应用构建器");

  #[cfg(debug_assertions)]
  println!("[调试] 🔍 查找自定义图标...");

  let icon_extensions = ["png", "ico", "jpg", "jpeg"];
  let mut icon_path_str: Option<String> = None;

  for (_index, ext) in icon_extensions.iter().enumerate() {
    let candidate = data_dir.join(format!("图标.{}", ext));

    #[cfg(debug_assertions)]
    println!("[调试] 尝试 #{}: {}", _index + 1, candidate.display());

    if candidate.exists() {
      #[cfg(debug_assertions)]
      println!("[调试] ✅ 发现图标文件：{:?} (格式：{})", candidate, ext);
      icon_path_str = Some(candidate.to_string_lossy().to_string());
      break;
    } else {
      #[cfg(debug_assertions)]
      println!("[调试] ⏭️  未找到：{:?}", candidate);
    }
  }

  let icon_path_str = match icon_path_str {
    Some(path) => {
      #[cfg(debug_assertions)]
      eprintln!("[调试] 🎨 将使用自定义图标：{}", path);
      path
    }
    None => {
      #[cfg(debug_assertions)]
      eprintln!("[调试] ℹ️  未找到自定义图标，使用默认图标");
      String::new()
    }
  };

  #[cfg(debug_assertions)]
  println!("[调试] 设置 WebView2 数据目录");

  #[cfg(debug_assertions)]
  println!("[调试] 数据目录路径：{:?}", data_dir);

  if let Err(_e) = fs::create_dir_all(&data_dir) {
    #[cfg(debug_assertions)]
    {
      eprintln!("[调试] ❌ 创建数据目录失败：{:?}", _e);
      eprintln!("      无法创建数据目录：{:?}", _e);
    }
  } else {
    #[cfg(debug_assertions)]
    eprintln!("[调试] ✅ 数据目录创建成功");
    env::set_var("WEBVIEW2_USER_DATA_FOLDER", data_dir.to_str().unwrap());
    #[cfg(debug_assertions)]
    eprintln!("[调试] 环境变量已设置：{}", data_dir.to_str().unwrap());
  }

  tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    .setup(move |app| {
      #[cfg(debug_assertions)]
      println!("[调试] === 进入 setup 钩子函数 ===");

      let config_path = exe_dir.join("配置.json");
      #[cfg(debug_assertions)]
      println!("[调试] 配置文件路径：{:?}", config_path);

      if !config_path.exists() {
        #[cfg(debug_assertions)]
        {
          println!("[调试] ❌ 配置文件不存在");
          println!("错误：未在程序同级目录找到 '配置.json'");
        }
        return Err("缺少配置文件".into());
      }

      #[cfg(debug_assertions)]
      println!("[调试] ✅ 配置文件存在，开始读取...");

      let content = fs::read_to_string(&config_path)?;
      #[cfg(debug_assertions)]
      println!("[调试] 配置文件内容：{}", content);

      let json: Value = serde_json::from_str(&content)?;
      #[cfg(debug_assertions)]
      println!("[调试] ✅ JSON 解析成功：{:?}", json);

      let url = json["网址"]
        .as_str()
        .ok_or("配置文件中必须包含 '网址' 字段")?;
      #[cfg(debug_assertions)]
      println!("[调试] ✅ 提取网址：{}", url);

      let title = json["标题"].as_str().unwrap_or("Tauri Web 秦曱凧");
      #[cfg(debug_assertions)]
      println!("[调试] ✅ 提取标题：{}", title);

      #[cfg(debug_assertions)]
      println!("[调试] 🔄 开始创建窗口...");
      #[cfg(debug_assertions)]
      println!("[调试] URL: {}", url);

      let parsed_url = match url.parse::<url::Url>() {
        Ok(u) => {
          #[cfg(debug_assertions)]
          println!("[调试] ✅ URL 解析成功");
          u
        }
        Err(e) => {
          #[cfg(debug_assertions)]
          eprintln!("[调试] ❌ URL 解析失败：{:?}", e);
          return Err(format!("URL 格式错误 '{}': {}", url, e).into());
        }
      };

      let mut window_builder =
        WebviewWindowBuilder::new(app, "main", WebviewUrl::External(parsed_url))
          .title(title)
          .inner_size(1200.0, 900.0);

      if !icon_path_str.is_empty() && Path::new(&icon_path_str).exists() {
        #[cfg(debug_assertions)]
        println!("[调试] 🎨 加载自定义图标：{}", icon_path_str);

        match load_icon_from_file(&icon_path_str) {
          Ok(icon) => {
            #[cfg(debug_assertions)]
            println!("[调试] ✅ 图标加载成功");
            window_builder = window_builder.icon(icon).expect("设置图标失败");
          }
          Err(_e) => {
            #[cfg(debug_assertions)]
            eprintln!("[调试] ❌ 图标加载失败：{:?}", _e);
          }
        }
      } else {
        #[cfg(debug_assertions)]
        println!("[调试] ℹ️  使用默认图标");
      }

      let _window = window_builder.build()?;

      #[cfg(debug_assertions)]
      {
        println!("[调试] ✅ 窗口创建成功");
        println!("[调试] 标题：{}", title);
        println!("[调试] URL: {}", url);
      }

      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("运行程序时出错");

  #[cfg(debug_assertions)]
  println!("[调试] === 程序结束 ===");
}

// 图标加载辅助函数
#[cfg(target_os = "windows")]
fn load_icon_from_file<P: AsRef<Path>>(
  path: P,
) -> Result<tauri::image::Image<'static>, Box<dyn std::error::Error>> {
  use image::ImageReader;
  use std::fs::File;
  use std::io::BufReader;

  let file = File::open(path.as_ref())?;
  let reader = BufReader::new(file);

  let icon_image = ImageReader::new(reader).with_guessed_format()?.decode()?;
  let rgba = icon_image.to_rgba8();
  let (width, height) = rgba.dimensions();
  let rgba_data = rgba.into_raw();
  let slice: &'static [u8] = Box::leak(rgba_data.into_boxed_slice());

  Ok(tauri::image::Image::new(slice, width, height))
}
