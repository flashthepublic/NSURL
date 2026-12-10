
use extism_pdk::{plugin_fn, FnResult, Json, WithReturnCode};
use rs_plugin_common_interfaces::{url::{RsLink, RsLinkType}, PluginInformation, PluginType};
use url::Url;

/// The version Redseat shows for the plugin: the minor of the crate version
/// (0.N.0 is version N), so a release can't report an older number.
const PLUGIN_VERSION: u16 = parse_version(env!("CARGO_PKG_VERSION_MINOR"));

const fn parse_version(digits: &str) -> u16 {
    let bytes = digits.as_bytes();
    let mut value = 0u16;
    let mut i = 0;
    while i < bytes.len() {
        value = value * 10 + (bytes[i] - b'0') as u16;
        i += 1;
    }
    value
}

#[plugin_fn]
pub fn infos() -> FnResult<Json<PluginInformation>> {
    Ok(Json(
        PluginInformation { name: "NSURL".into(), capabilities: vec![PluginType::UrlParser], version: PLUGIN_VERSION, interface_version: 1, publisher: "lamruil".into(), description: "Parse more".into(), ..Default::default() }
    ))
}

#[plugin_fn]
pub fn parse(url: String) -> FnResult<Json<RsLink>> {
    parse_url(url).map(Json)
}

#[plugin_fn]
pub fn expand(Json(link): Json<RsLink>) -> FnResult<String> {
    expand_link(link)
}

pub fn parse_url(url: String) -> FnResult<RsLink> {
    let cleaned_url = url.split('?').collect::<Vec<_>>().first().unwrap().to_string();
    let splitted = cleaned_url.split('/').filter(|p| !p.is_empty()).collect::<Vec<_>>();
    let parsed_url = Url::parse(&url).map_err(|_| WithReturnCode::new(extism_pdk::Error::msg("mal formed"), 400))?;
   println!("{:?}", parsed_url.host_str());
    if parsed_url.host_str().unwrap_or("") == "mym.fans" {
       
        let id = splitted.last().unwrap().to_string();
        let link = RsLink {platform: "mym".into(), kind: Some(RsLinkType::Profile), id: id.to_owned(), file: None, user: Some(id), plugin: Some("lamruil".into())};
        Ok(link)
        
    } else if parsed_url.host_str().unwrap_or("") == "onlyfans.com" {
        // Only a profile (/<name>) is supported: a post (/<post-id>/<name>) or the home page is not.
        let segments = parsed_url.path_segments().map(|s| s.filter(|p| !p.is_empty()).collect::<Vec<_>>()).unwrap_or_default();
        if let [name] = segments.as_slice() {
            let id = name.to_string();
            let link = RsLink {platform: "onlyfans".into(), kind: Some(RsLinkType::Profile), id: id.to_owned(), file: None, user: Some(id), plugin: Some("lamruil".into())};
            Ok(link)
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if parsed_url.host_str().unwrap_or("") == "www.redgifs.com" {
        // Only a profile (/users/<name>) is supported: a clip (/watch/<id>) is not a user.
        let segments = parsed_url.path_segments().map(|s| s.filter(|p| !p.is_empty()).collect::<Vec<_>>()).unwrap_or_default();
        if let ["users", name] = segments.as_slice() {
            let id = name.to_string();
            let link = RsLink {platform: "redgifs".into(), kind: Some(RsLinkType::Profile), id: id.to_owned(), file: None, user: Some(id), plugin: Some("lamruil".into())};
            Ok(link)
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if parsed_url.host_str().unwrap_or("") == "www.voissa.com" {
        if url.contains("/profils/") {
            
            let id = splitted.last().unwrap().to_string();
            let link = RsLink {platform: "voissa".into(), kind: Some(RsLinkType::Profile), id: id.clone(), file: None, user: Some(id), plugin: Some("lamruil".into())};
            Ok(link)
            
        } else if url.contains("/xxx-photos/") {
            let id = splitted.last().unwrap().to_string();
            let link = RsLink {platform: "voissa".into(), kind: Some(RsLinkType::Photo), id, file: None, user: None, plugin: Some("lamruil".into())};
            Ok(link)
            
        } else if url.contains("/xxx-videos/") {
            let id = splitted.last().unwrap().to_string();
            let link = RsLink {platform: "voissa".into(), kind: Some(RsLinkType::Video), id, file: None, user: None, plugin: Some("lamruil".into())};
            Ok(link)
            
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if parsed_url.host_str().unwrap_or("") == "txxx.com" {
        if url.contains("/members/") {
            
            let id = splitted.last().unwrap().to_lowercase();
            let link = RsLink {platform: "txxx.com".into(), kind: Some(RsLinkType::Profile), id: id.clone(), file: None, user: Some(id), plugin: Some("lamruil".into())};
            Ok(link)
            
        } else if url.contains("/videos/") {
            let name = splitted.last().unwrap().to_lowercase();
            let id = splitted.get(splitted.len() - 2).unwrap().to_lowercase();
            let link = RsLink {platform: "txxx.com".into(), kind: Some(RsLinkType::Video), id: format!("{}/{}", id, name), file: None, user: None, plugin: Some("lamruil".into())};
            Ok(link)
            
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    }  else if parsed_url.host_str().unwrap_or("") == "fansly.com" {
        if url.contains("/post/") {
            
            let id = splitted.last().unwrap().to_string();
            let link = RsLink {platform: "fansly".into(), kind: Some(RsLinkType::Post), id: id.clone(), file: None, user: None, plugin: Some("lamruil".into())};
            Ok(link)
            
        } else  {
            let id = splitted.get(2).unwrap().to_string();
            let link = RsLink {platform: "fansly".into(), kind: Some(RsLinkType::Profile), id: id.clone(), file: None, user: Some(id), plugin: Some("lamruil".into())};
            Ok(link)
            
        }
    } else if parsed_url.host_str().unwrap_or("").contains("pornhub.com") {
        if url.contains("?viewkey") {
            
            let id = url.split("=").last().unwrap().to_string();
            let link = RsLink {platform: "pornhub".into(), kind: Some(RsLinkType::Post), id, file: None, user: None, plugin: Some("lamruil".into())};
            Ok(link)
            
        } else  {
            let id = splitted.last().unwrap().to_string();
            let link = RsLink {platform: "pornhub".into(), kind: Some(RsLinkType::Profile), id: id.clone(), file: None, user: Some(id), plugin: Some("lamruil".into())};
            Ok(link)
            
        }
    } else if parsed_url.host_str().unwrap_or("").contains("hentaifox.com") {
        if url.contains("/gallery/") {
            
            let id = splitted.last().unwrap().to_string();
            let link = RsLink {platform: "hentaifox".into(), kind: Some(RsLinkType::Post), id, file: None, user: None, plugin: Some("lamruil".into())};
            Ok(link)
            
        } else if url.contains("/artist/") {
            let id = splitted.last().unwrap().to_string();
            let link = RsLink {platform: "hentaifox".into(), kind: Some(RsLinkType::Profile), id: id.clone(), file: None, user: Some(id), plugin: Some("lamruil".into())};
            Ok(link)
            
        } else if url.contains("/character/") {
            let id = splitted.last().unwrap().to_string();
            let link = RsLink {platform: "hentaifox".into(), kind: Some(RsLinkType::Profile), id: format!("character|{}", id), file: None, user: Some(format!("character|{}", id)), plugin: Some("lamruil".into())};
            Ok(link)
            
        } else if url.contains("/group/") {
            let id = splitted.last().unwrap().to_string();
            let link = RsLink {platform: "hentaifox".into(), kind: Some(RsLinkType::Profile), id: format!("group|{}", id), file: None, user: Some(format!("character|{}", id)), plugin: Some("lamruil".into())};
            Ok(link)
            
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if parsed_url.host_str().unwrap_or("") == "forums.socialmediagirls.com" && url.contains("/threads/") {

            let id = splitted.get(3).unwrap().to_string();
            let link = RsLink {platform: "socialmediagirls".into(), kind: Some(RsLinkType::Profile), id: id.clone(), file: None, user: None, plugin: Some("lamruil".into())};
            Ok(link)
    } else if parsed_url.host_str().unwrap_or("") == "simpcity.su" && url.contains("/threads/") {

        let id = splitted.get(3).unwrap().to_string();
        let link = RsLink {platform: "simpcity".into(), kind: Some(RsLinkType::Profile), id: id.clone(), file: None, user: None, plugin: Some("lamruil".into())};
        Ok(link)
    } else if parsed_url.host_str().unwrap_or("") == "coomer.su" {
        if url.contains("/post/") {
            let site = splitted.get(2).unwrap().to_string();
            let user = splitted.get(4).unwrap().to_string();
            let id = splitted.get(6).unwrap().to_string();
            let link = RsLink {platform: "coomer".into(), kind: Some(RsLinkType::Post), id: format!("{}|{}|{}", site, user, id), file: None, user: Some(user.to_string()), plugin: Some("lamruil".into())};
            Ok(link)
        } else {
            let site = splitted.get(2).unwrap().to_string();
            let id = splitted.get(4).unwrap().to_string();
            let link = RsLink {platform: "coomer".into(), kind: Some(RsLinkType::Profile), id: format!("{}|{}", site, id), file: None, user: None, plugin: Some("lamruil".into())};
            Ok(link)
        }
    } else if parsed_url.host_str().unwrap_or("") == "www.erome.com" && url.contains("/a/") {

        let id = splitted.get(3).unwrap().to_string();
        let link = RsLink {platform: "erome".into(), kind: Some(RsLinkType::Post), id: id.clone(), file: None, user: None, plugin: Some("lamruil".into())};
        Ok(link)
    } else if parsed_url.host_str().unwrap_or("") == "www.erome.com" && splitted.len() == 3 {

        let id = splitted.get(2).unwrap().to_string();
        let link = RsLink {platform: "erome".into(), kind: Some(RsLinkType::Profile), id: id.clone(), file: None, user: None, plugin: Some("lamruil".into())};
        Ok(link)
    } else {
        Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
    }
}

pub fn expand_link(link: RsLink) -> FnResult<String> {
    if link.platform == "mym" {
       Ok(format!("https://mym.fans/{}", link.id)) 
    } else if link.platform == "onlyfans" {
        Ok(format!("https://onlyfans.com/{}", link.id)) 
     } else if link.platform == "voissa" {
        if link.kind == Some(RsLinkType::Profile) {
            Ok(format!("https://www.voissa.com/profils/{}", link.id))
        } else if link.kind == Some(RsLinkType::Photo) {
            Ok(format!("https://www.voissa.com/xxx-photos/{}", link.id)) 
        } else if link.kind == Some(RsLinkType::Video) {
            Ok(format!("https://www.voissa.com/xxx-videos/{}", link.id)) 
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if link.platform == "txxx.com" {
        if link.kind == Some(RsLinkType::Profile) {
            Ok(format!("https://txxx.com/members/{}/", link.id))
        } else if link.kind == Some(RsLinkType::Video) {
            Ok(format!("https://txxx.com/videos/{}/", link.id)) 
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if link.platform == "fansly" {
        if link.kind == Some(RsLinkType::Profile) {
            Ok(format!("https://fansly.com/{}/posts", link.id))
        } else if link.kind == Some(RsLinkType::Post) {
            Ok(format!("https://fansly.com/post/{}", link.id)) 
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if link.platform == "redgifs" {
        if link.kind == Some(RsLinkType::Profile) {
            Ok(format!("https://www.redgifs.com/users/{}", link.id))
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if link.platform == "pornhub" {
        if link.kind == Some(RsLinkType::Profile) {
            Ok(format!("https://www.pornhub.com/model/{}", link.id))
        } else if link.kind == Some(RsLinkType::Post) {
            Ok(format!("https://www.pornhub.com/view_video.php?viewkey={}", link.id)) 
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if link.platform == "hentaifox" {
        if link.kind == Some(RsLinkType::Post) {
            Ok(format!("https://hentaifox.com/gallery/{}/", link.id))
        } else if link.kind == Some(RsLinkType::Profile) {
            let spl = link.id.split("|").map(|s| s.to_string()).collect::<Vec<String>>();
            if spl.len() == 2 {
                Ok(format!("https://hentaifox.com/{}/{}/", spl.get(0).unwrap_or(&"".to_string()), spl.get(1).unwrap_or(&"".to_string()))) 
            } else {
                Ok(format!("https://hentaifox.com/artist/{}/", spl.get(0).unwrap_or(&"".to_string()))) 
            }
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if link.platform == "socialmediagirls" {
        if link.kind == Some(RsLinkType::Profile) {
            Ok(format!("https://forums.socialmediagirls.com/threads/{}/", link.id))
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if link.platform == "simpcity" {
        if link.kind == Some(RsLinkType::Profile) {
            Ok(format!("https://simpcity.su/threads/{}/", link.id))
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if link.platform == "coomer" {
        if link.kind == Some(RsLinkType::Profile) {
            let spl = link.id.split("|").map(|s| s.to_string()).collect::<Vec<String>>();

            Ok(format!("https://coomer.su/{}/user/{}", spl.get(0).unwrap_or(&"".to_string()), spl.get(1).unwrap_or(&"".to_string())))
        } else if link.kind == Some(RsLinkType::Post) {
            let spl = link.id.split("|").map(|s| s.to_string()).collect::<Vec<String>>();

            Ok(format!("https://coomer.su/{}/user/{}/post/{}", spl.get(0).unwrap_or(&"".to_string()), spl.get(1).unwrap_or(&"".to_string()),  spl.get(2).unwrap_or(&"".to_string())))
        } else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else if link.platform == "erome" {
        if link.kind == Some(RsLinkType::Post) {
            Ok(format!("https://www.erome.com/a/{}", link.id))
        } else if link.kind == Some(RsLinkType::Profile) {
            Ok(format!("https://www.erome.com/{}", link.id))
        }else {
            Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
        }
    } else {
        Err(WithReturnCode::new(extism_pdk::Error::msg("Not supported"), 404))
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    // region: mym
    #[test]
    fn url_mym() -> FnResult<()>{
        let url = "https://mym.fans/Aliasecret";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "Aliasecret");
        assert_eq!(result.platform, "mym");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, Some("Aliasecret".to_string()));

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
   
    // endregion: mym 

    // region: redgifs
    #[test]
    fn url_redgifs_profile() -> FnResult<()>{
        let url = "https://www.redgifs.com/users/someone";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "someone");
        assert_eq!(result.platform, "redgifs");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, Some("someone".to_string()));

        let expanded = expand_link(result)?;
        assert_eq!(url, expanded);

        Ok(())
    }

    #[test]
    fn url_redgifs_clip_is_not_a_profile() {
        assert!(parse_url("https://www.redgifs.com/watch/someclipid".to_string()).is_err());
    }
    // endregion: redgifs

    // region: onlyfans
    #[test]
    fn url_onlyfans_profile() -> FnResult<()>{
        let url = "https://onlyfans.com/someone";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "someone");
        assert_eq!(result.platform, "onlyfans");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, Some("someone".to_string()));

        let expanded = expand_link(result)?;
        assert_eq!(url, expanded);

        Ok(())
    }

    #[test]
    fn url_onlyfans_other_pages_are_not_profiles() {
        assert!(parse_url("https://onlyfans.com/".to_string()).is_err());
        assert!(parse_url("https://onlyfans.com/123456789/someone".to_string()).is_err());
    }
    // endregion: onlyfans

    // region: voissa
    #[test]
    fn url_voissa() -> FnResult<()>{
        let url = "https://www.voissa.com/profils/aliaadventures";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "aliaadventures");
        assert_eq!(result.platform, "voissa");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, Some("aliaadventures".to_string()));

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    #[test]
    fn url_voissa_photo() -> FnResult<()>{
        let url = "https://www.voissa.com/xxx-photos/vous-aimez-blanc_661d39043dd0fe136fa9eb92";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "vous-aimez-blanc_661d39043dd0fe136fa9eb92");
        assert_eq!(result.platform, "voissa");
        assert_eq!(result.kind, Some(RsLinkType::Photo));
        assert_eq!(result.user, None);

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    
    #[test]
    fn url_voissa_video() -> FnResult<()>{
        let url = "https://www.voissa.com/xxx-videos/vous-venez_65e232d8ad43a107d222ee31";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "vous-venez_65e232d8ad43a107d222ee31");
        assert_eq!(result.platform, "voissa");
        assert_eq!(result.kind, Some(RsLinkType::Video));
        assert_eq!(result.user, None);

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }

    // endregion: voissa 

    // region: txxx
    #[test]
    fn url_txxx() -> FnResult<()>{
        let url = "https://txxx.com/members/4008815/";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "4008815");
        assert_eq!(result.platform, "txxx.com");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, Some("4008815".to_string()));

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    #[test]
    fn url_txxx_video() -> FnResult<()>{
        let url = "https://txxx.com/videos/20027945/chloe-sanchez-suce-deux-mecs-dans-un-champ/";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "20027945/chloe-sanchez-suce-deux-mecs-dans-un-champ");
        assert_eq!(result.platform, "txxx.com");
        assert_eq!(result.kind, Some(RsLinkType::Video));
        assert_eq!(result.user, None);

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    // endregion: txxx 


    // region: fansly
    #[test]
    fn url_fansly() -> FnResult<()>{
        let url = "https://fansly.com/FlashingEmma/posts";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "FlashingEmma");
        assert_eq!(result.platform, "fansly");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, Some("FlashingEmma".to_string()));

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    #[test]
    fn url_fansly_post() -> FnResult<()>{
        let url = "https://fansly.com/post/537263779491098624";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "537263779491098624");
        assert_eq!(result.platform, "fansly");
        assert_eq!(result.kind, Some(RsLinkType::Post));
        assert_eq!(result.user, None);

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    // endregion: fansly 

      // region: Pornhub
      #[test]
      fn url_pornhub() -> FnResult<()>{
          let url = "https://www.pornhub.com/model/serenity-cox";
          let result = parse_url(url.to_string())?;
  
          assert_eq!(result.id, "serenity-cox");
          assert_eq!(result.platform, "pornhub");
          assert_eq!(result.kind, Some(RsLinkType::Profile));
          assert_eq!(result.user, Some("serenity-cox".to_string()));
  
          let expanded = expand_link(result)?; 
          assert_eq!(url, expanded);
  
          Ok(())
      }
      #[test]
      fn url_pornhub_post() -> FnResult<()>{
          let url = "https://www.pornhub.com/view_video.php?viewkey=668360e027dbe";
          let result = parse_url(url.to_string())?;
  
          assert_eq!(result.id, "668360e027dbe");
          assert_eq!(result.platform, "pornhub");
          assert_eq!(result.kind, Some(RsLinkType::Post));
          assert_eq!(result.user, None);
  
          let expanded = expand_link(result)?; 
          assert_eq!(url, expanded);
  
          Ok(())
      }
      // endregion: pornhub 

    // region: hentaifox
    #[test]
    fn url_hentaifox() -> FnResult<()>{
        let url = "https://hentaifox.com/artist/sifarid/";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "sifarid");
        assert_eq!(result.platform, "hentaifox");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, Some("sifarid".to_string()));

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }

    #[test]
    fn url_hentaifox_char() -> FnResult<()>{
        let url = "https://hentaifox.com/character/kaela-kovalskia/";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "character|kaela-kovalskia");
        assert_eq!(result.platform, "hentaifox");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, Some("character|kaela-kovalskia".to_string()));

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    #[test]
    fn url_hentaifox_post() -> FnResult<()>{
        let url = "https://hentaifox.com/gallery/126992/";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "126992");
        assert_eq!(result.platform, "hentaifox");
        assert_eq!(result.kind, Some(RsLinkType::Post));
        assert_eq!(result.user, None);

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    // endregion: hentaifox 

    // region: Socialmediagirls
    #[test]
    fn url_smg_post() -> FnResult<()>{
        let url = "https://forums.socialmediagirls.com/threads/bitchinbubba.1668/page-42#comment-3013549";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "bitchinbubba.1668");
        assert_eq!(result.platform, "socialmediagirls");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, None);

        let expanded = expand_link(result)?; 
        assert_eq!("https://forums.socialmediagirls.com/threads/bitchinbubba.1668/", expanded);

        Ok(())
    }
    // endregion: Socialmediagirls 

    // region: Socialmediagirls
    #[test]
    fn url_coomer_profile() -> FnResult<()>{
        let url = "https://coomer.su/onlyfans/user/leolulu";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "onlyfans|leolulu");
        assert_eq!(result.platform, "coomer");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, None);

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    #[test]
    fn url_coomer_post() -> FnResult<()>{
        let url = "https://coomer.su/onlyfans/user/leolulu/post/1081529021";
        let result = parse_url(url.to_string())?;

        assert_eq!(result.id, "onlyfans|leolulu|1081529021");
        assert_eq!(result.platform, "coomer");
        assert_eq!(result.kind, Some(RsLinkType::Post));
        assert_eq!(result.user, Some("leolulu".to_string()));

        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    // endregion: Socialmediagirls 

    #[test]
    fn url_erome_post() -> FnResult<()>{
        let url = "https://www.erome.com/a/1D4dsGjt";
        let result = parse_url(url.to_string())?;
        assert_eq!(result.id, "1D4dsGjt");
        assert_eq!(result.platform, "erome");
        assert_eq!(result.kind, Some(RsLinkType::Post));
        assert_eq!(result.user, None);
        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    #[test]
    fn url_erome_profile() -> FnResult<()>{
        let url = "https://www.erome.com/adelene";
        let result = parse_url(url.to_string())?;
        assert_eq!(result.id, "adelene");
        assert_eq!(result.platform, "erome");
        assert_eq!(result.kind, Some(RsLinkType::Profile));
        assert_eq!(result.user, None);
        let expanded = expand_link(result)?; 
        assert_eq!(url, expanded);

        Ok(())
    }
    // endregion: Socialmediagirls 

    
    //
}
